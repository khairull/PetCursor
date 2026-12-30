package id.my.elkhair.pocketpaws.overlay

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.content.pm.ServiceInfo
import android.content.res.Configuration
import android.graphics.PixelFormat
import android.graphics.SurfaceTexture
import android.hardware.input.InputManager
import android.os.BatteryManager
import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.os.SystemClock
import android.provider.Settings
import android.view.Choreographer
import android.view.Gravity
import android.view.MotionEvent
import android.view.Surface
import android.view.TextureView
import android.view.View
import android.view.WindowManager
import androidx.core.app.NotificationCompat
import androidx.core.content.ContextCompat
import id.my.elkhair.pocketpaws.MainActivity
import id.my.elkhair.pocketpaws.R
import id.my.elkhair.pocketpaws.audio.SmartSoundPlayer
import id.my.elkhair.pocketpaws.data.PetPreferences
import id.my.elkhair.pocketpaws.data.PetSettings
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import id.my.elkhair.pocketpaws.notif.PetNotificationListener
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch
import org.json.JSONArray
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.abs
import kotlin.math.roundToInt

class PetOverlayService : Service() {

    companion object {
        const val ACTION_START = "id.my.elkhair.petscreen.ACTION_START"
        const val ACTION_TOGGLE_HIDE = "id.my.elkhair.petscreen.ACTION_TOGGLE_HIDE"
        const val ACTION_TOGGLE_LASER = "id.my.elkhair.petscreen.ACTION_TOGGLE_LASER"
        const val ACTION_STOP = "id.my.elkhair.petscreen.ACTION_STOP"

        private const val CHANNEL_ID = "pet_screen_overlay"
        private const val NOTIFICATION_ID = 1001

        private val _isRunning = MutableStateFlow(false)
        val isRunning: StateFlow<Boolean> = _isRunning.asStateFlow()

        private val _isLaserActive = MutableStateFlow(false)
        val isLaserActive: StateFlow<Boolean> = _isLaserActive.asStateFlow()

        fun start(context: Context) {
            val intent = Intent(context, PetOverlayService::class.java).apply {
                action = ACTION_START
            }
            ContextCompat.startForegroundService(context, intent)
        }

        fun toggleHide(context: Context) {
            val intent = Intent(context, PetOverlayService::class.java).apply {
                action = ACTION_TOGGLE_HIDE
            }
            context.startService(intent)
        }

        fun toggleLaser(context: Context) {
            val intent = Intent(context, PetOverlayService::class.java).apply {
                action = ACTION_TOGGLE_LASER
            }
            ContextCompat.startForegroundService(context, intent)
        }

        fun stop(context: Context) {
            val intent = Intent(context, PetOverlayService::class.java).apply {
                action = ACTION_STOP
            }
            context.startService(intent)
        }
    }

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
    private val mainHandler = Handler(Looper.getMainLooper())

    // Dedicated single-thread render worker so wgpu NEVER blocks the Main UI Thread
    private var renderThread: HandlerThread? = null
    private var renderHandler: Handler? = null
    private val frameInFlight = AtomicBoolean(false)

    private lateinit var windowManager: WindowManager
    private lateinit var prefs: PetPreferences
    private lateinit var soundPlayer: SmartSoundPlayer

    @Volatile
    private var currentSettings = PetSettings()
    @Volatile
    private var currentAnimal = "cat"
    private val styleAnimalMap = mutableMapOf<String, String>()

    // Owned & accessed strictly on renderThread
    private var engineHandle: Long = 0L
    private var attachedSurface: Surface? = null

    // Compact pet-sized overlay TextureView (NEVER MATCH_PARENT so apps like GitHub/Settings
    // are never marked obscured or blocked by Android 12+ BLOCK_UNTRUSTED_TOUCHES!)
    private var textureView: TextureView? = null
    private var textureViewParams: WindowManager.LayoutParams? = null
    private var maxSafeOverlayAlpha: Float = 1.0f
    private var lastWinX = Int.MIN_VALUE
    private var lastWinY = Int.MIN_VALUE
    private var lastCanvasW = -1
    private var lastCanvasH = -1
    private var lastAppliedAlpha = -1f
    private var lastTvTouchable = false

    private var shakeDetector: ShakeDetector? = null
    @Volatile
    private var isFullscreenNow = false

    // Separate tiny touch hitbox window (updated lazily so pet can be tapped/dragged + detects ACTION_OUTSIDE)
    private var touchHitboxView: View? = null
    private var touchHitboxParams: WindowManager.LayoutParams? = null
    private var lastHitboxX = Int.MIN_VALUE
    private var lastHitboxY = Int.MIN_VALUE
    private var lastHitboxUpdateMs = 0L

    private var keyboardProbe: KeyboardProbeView? = null
    private var laserOverlay: LaserPlayOverlayView? = null
    @Volatile
    private var activeKeyboardTopPx: Int = Int.MAX_VALUE

    @Volatile
    private var screenOn = true
    @Volatile
    private var targetMinIntervalNs = 16_000_000L
    private var lastSubmittedVSyncNs = 0L
    private var lastSimNanos = 0L

    // Touch gesture tracking (stroke/petting vs drag vs double-tap dizzy vs long-press laser)
    private var downRawX = 0f
    private var downRawY = 0f
    private var prevRawX = 0f
    private var prevRawY = 0f
    private var lastTouchTimeMs = 0L
    private var lastTapUpMs = 0L
    private var rubDistancePx = 0f
    private var lastDirX = 0f
    private var lastDirY = 0f
    private var rubReversals = 0
    private var isDragging = false
    private var isPetting = false
    private var longPressTriggered = false

    private val longPressRunnable = Runnable {
        if (!isDragging && !isPetting) {
            longPressTriggered = true
            if (laserOverlay != null) stopLaserMode() else startLaserMode()
        }
    }

    private val choreographerCallback = object : Choreographer.FrameCallback {
        override fun doFrame(frameTimeNanos: Long) {
            if (!screenOn) return
            Choreographer.getInstance().postFrameCallback(this)

            if (frameTimeNanos - lastSubmittedVSyncNs < targetMinIntervalNs) return
            if (!frameInFlight.compareAndSet(false, true)) return

            lastSubmittedVSyncNs = frameTimeNanos
            val rh = renderHandler
            if (rh == null) {
                frameInFlight.set(false)
                return
            }
            rh.post {
                try {
                    stepAndRenderOnWorker(frameTimeNanos)
                } finally {
                    frameInFlight.set(false)
                }
            }
        }
    }

    private val systemReceiver = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            when (intent.action) {
                Intent.ACTION_SCREEN_OFF -> {
                    screenOn = false
                    stopLaserMode()
                    shakeDetector?.stop()
                    Choreographer.getInstance().removeFrameCallback(choreographerCallback)
                }
                Intent.ACTION_SCREEN_ON -> {
                    screenOn = true
                    lastSimNanos = SystemClock.elapsedRealtimeNanos()
                    lastSubmittedVSyncNs = 0L
                    if (currentSettings.shakeReaction) {
                        shakeDetector?.start()
                    }
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeOnScreenOn(engineHandle)
                        }
                    }
                    Choreographer.getInstance().postFrameCallback(choreographerCallback)
                }
                Intent.ACTION_BATTERY_CHANGED -> {
                    if (!currentSettings.batteryReactions) return
                    val level = intent.getIntExtra(BatteryManager.EXTRA_LEVEL, -1)
                    val scale = intent.getIntExtra(BatteryManager.EXTRA_SCALE, 100).coerceAtLeast(1)
                    val pct = if (level >= 0) (level * 100 / scale) else 80
                    val status = intent.getIntExtra(BatteryManager.EXTRA_STATUS, -1)
                    val charging = status == BatteryManager.BATTERY_STATUS_CHARGING ||
                        status == BatteryManager.BATTERY_STATUS_FULL
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeSetBattery(engineHandle, pct, charging)
                        }
                    }
                }
            }
        }
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        windowManager = getSystemService(WINDOW_SERVICE) as WindowManager
        prefs = PetPreferences(this)
        soundPlayer = SmartSoundPlayer(this)

        createNotificationChannel()
        startAsForeground(hidden = false)

        if (!Settings.canDrawOverlays(this) || !NativePetBridge.ensureLoaded()) {
            stopSelf()
            return
        }

        val thread = HandlerThread("PetRenderThread").apply { start() }
        renderThread = thread
        renderHandler = Handler(thread.looper)

        loadBuiltinAnimalMap()
        initEngineAndViews()
        initShakeAndNotifications()
        registerReceivers()
        observeSettings()

        _isRunning.value = true
        lastSimNanos = SystemClock.elapsedRealtimeNanos()
        Choreographer.getInstance().postFrameCallback(choreographerCallback)
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        val dm = resources.displayMetrics
        val density = dm.density.coerceAtLeast(1f)
        val screenWDp = dm.widthPixels / density
        val screenHDp = dm.heightPixels / density
        renderHandler?.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeUpdateScreen(
                    engineHandle,
                    screenWDp,
                    screenHDp,
                    density,
                    36f,
                    48f
                )
            }
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> {
                stopSelf()
                return START_NOT_STICKY
            }
            ACTION_TOGGLE_HIDE -> {
                scope.launch {
                    prefs.setPetHidden(!currentSettings.petHidden)
                }
            }
            ACTION_TOGGLE_LASER -> {
                if (laserOverlay != null) stopLaserMode() else startLaserMode()
            }
        }
        return START_STICKY
    }

    private fun startLaserMode() {
        if (laserOverlay != null || !Settings.canDrawOverlays(this)) return
        val overlay = LaserPlayOverlayView(
            context = this,
            onLaserPoint = { xDp, yDp ->
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        NativePetBridge.nativeOnLaserTarget(engineHandle, xDp, yDp)
                    }
                }
            },
            onExit = { stopLaserMode() }
        )
        laserOverlay = overlay
        _isLaserActive.value = true
        runCatching { windowManager.addView(overlay, overlay.createLayoutParams()) }
    }

    private fun stopLaserMode() {
        val overlay = laserOverlay ?: return
        laserOverlay = null
        _isLaserActive.value = false
        runCatching { windowManager.removeView(overlay) }
    }

    override fun onDestroy() {
        _isRunning.value = false
        screenOn = false
        mainHandler.removeCallbacks(longPressRunnable)
        Choreographer.getInstance().removeFrameCallback(choreographerCallback)

        runCatching { unregisterReceiver(systemReceiver) }

        shakeDetector?.stop()
        shakeDetector = null

        stopLaserMode()

        keyboardProbe?.let { runCatching { windowManager.removeView(it) } }
        keyboardProbe = null

        touchHitboxView?.let { runCatching { windowManager.removeView(it) } }
        touchHitboxView = null

        textureView?.let { runCatching { windowManager.removeView(it) } }
        textureView = null
        textureViewParams = null

        val rh = renderHandler
        val rt = renderThread
        renderHandler = null
        renderThread = null

        if (rh != null && rt != null) {
            rh.post {
                if (engineHandle != 0L) {
                    NativePetBridge.nativeDetachSurface(engineHandle)
                    NativePetBridge.nativeDestroyEngine(engineHandle)
                    engineHandle = 0L
                }
                attachedSurface?.release()
                attachedSurface = null
                rt.quitSafely()
            }
        }

        soundPlayer.release()
        scope.cancel()
        super.onDestroy()
    }

    private fun loadBuiltinAnimalMap() {
        runCatching {
            val arr = JSONArray(NativePetBridge.nativeGetBuiltinsJson())
            for (i in 0 until arr.length()) {
                val obj = arr.getJSONObject(i)
                styleAnimalMap[obj.getString("id")] = obj.optString("animal", "cat")
            }
        }
    }

    private fun initEngineAndViews() {
        val dm = resources.displayMetrics
        val density = dm.density.coerceAtLeast(1f)
        val screenWDp = dm.widthPixels / density
        val screenHDp = dm.heightPixels / density
        val defaultBoxPx = (140 * density).roundToInt().coerceAtLeast(96)

        // Create engine on render thread
        renderHandler?.post {
            engineHandle = NativePetBridge.nativeCreateEngine(
                screenWDp = screenWDp,
                screenHDp = screenHDp,
                density = density,
                previewMode = false
            )
            val s = currentSettings
            applyStyleToEngine(engineHandle, s)
            NativePetBridge.nativeSetPetSize(engineHandle, s.petSize)
            NativePetBridge.nativeSetKeyboardMode(engineHandle, s.keyboardMode)
            NativePetBridge.nativeSetAutoRoaming(engineHandle, s.autoRoaming)
            NativePetBridge.nativeSetToy(engineHandle, s.toy)
            NativePetBridge.nativeSetPower(engineHandle, s.power)
            NativePetBridge.nativeSetPowerColor(engineHandle, s.powerColor)
            NativePetBridge.nativeSetUserHidden(engineHandle, s.petHidden)
        }

        // Android 12+ (API 31+) blocks touches through FLAG_NOT_TOUCHABLE overlays whose
        // WindowManager alpha exceeds InputManager.maximumObscuringOpacityForTouch (0.8f).
        maxSafeOverlayAlpha = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
            val im = getSystemService(InputManager::class.java)
            (im?.maximumObscuringOpacityForTouch ?: 0.8f).coerceIn(0.5f, 0.8f)
        } else {
            1.0f
        }

        // Android 12+ (API 31+) clamps alpha of FLAG_NOT_TOUCHABLE overlays to 0.8f max.
        // When user wants 100% solid pet (petOpacity >= 0.99f), we omit FLAG_NOT_TOUCHABLE on the
        // compact pet-sized TextureView so SurfaceFlinger renders true 1.0f solid opacity (while
        // leaving >85% of the screen completely unobscured). When user enables Transparency (<= 80%),
        // we restore FLAG_NOT_TOUCHABLE so touches pass right through the pet box to apps underneath!
        val initialOpacity = currentSettings.petOpacity.coerceIn(0.5f, 1.0f)
        val initialSolid = initialOpacity >= 0.99f
        val startX = (dm.widthPixels - defaultBoxPx) / 2
        val startY = (dm.heightPixels * 0.6f).roundToInt()
        val baseTvFlags = WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
            WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
            WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS
        val tvParams = WindowManager.LayoutParams(
            defaultBoxPx,
            defaultBoxPx,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            if (initialSolid) baseTvFlags else (baseTvFlags or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE),
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = startX
            y = startY
            alpha = initialOpacity
        }
        textureViewParams = tvParams
        lastTvTouchable = initialSolid

        val tv = TextureView(this).apply {
            isOpaque = false
            setOnTouchListener { _, event -> handlePetTouch(event) }
            surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                override fun onSurfaceTextureAvailable(st: SurfaceTexture, width: Int, height: Int) {
                    val (bw, bh) = capBufferSize(width, height, 768)
                    st.setDefaultBufferSize(bw, bh)
                    renderHandler?.post {
                        if (engineHandle == 0L) return@post
                        attachedSurface?.release()
                        val surface = Surface(st)
                        attachedSurface = surface
                        NativePetBridge.nativeAttachSurface(engineHandle, surface, bw, bh)
                    }
                }

                override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, width: Int, height: Int) {
                    val (bw, bh) = capBufferSize(width, height, 768)
                    st.setDefaultBufferSize(bw, bh)
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeResizeSurface(engineHandle, bw, bh)
                        }
                    }
                }

                override fun onSurfaceTextureDestroyed(st: SurfaceTexture): Boolean {
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeDetachSurface(engineHandle)
                        }
                        attachedSurface?.release()
                        attachedSurface = null
                    }
                    return true
                }

                override fun onSurfaceTextureUpdated(st: SurfaceTexture) = Unit
            }
        }
        lastWinX = startX
        lastWinY = startY
        lastCanvasW = defaultBoxPx
        lastCanvasH = defaultBoxPx
        lastAppliedAlpha = initialOpacity
        textureView = tv
        windowManager.addView(tv, tvParams)

        // 2) Small transparent touch hitbox over the pet body (receives direct tap/drag & ACTION_OUTSIDE)
        val hitboxSizePx = (88 * density).roundToInt().coerceAtLeast(72)
        val hitboxParams = WindowManager.LayoutParams(
            hitboxSizePx,
            hitboxSizePx,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_WATCH_OUTSIDE_TOUCH or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN or
                WindowManager.LayoutParams.FLAG_LAYOUT_NO_LIMITS,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            x = (dm.widthPixels - hitboxSizePx) / 2
            y = (dm.heightPixels * 0.6f).roundToInt()
        }
        touchHitboxParams = hitboxParams

        val hitbox = View(this).apply {
            setOnTouchListener { _, event -> handlePetTouch(event) }
        }
        touchHitboxView = hitbox
        windowManager.addView(hitbox, hitboxParams)

        // 3) 1px keyboard & fullscreen probe view
        val probe = KeyboardProbeView(
            context = this,
            windowManager = windowManager,
            onKeyboardChanged = { visible, keyboardTopDp, isLandscape ->
                val densityPx = resources.displayMetrics.density.coerceAtLeast(1f)
                activeKeyboardTopPx = if (visible) (keyboardTopDp * densityPx).roundToInt() else Int.MAX_VALUE
                if (visible) {
                    mainHandler.post { stopLaserMode() }
                }
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        NativePetBridge.nativeSetKeyboard(engineHandle, visible, keyboardTopDp, isLandscape)
                    }
                }
            },
            onFullscreenChanged = { isFullscreen ->
                isFullscreenNow = isFullscreen
                val shouldHideFs = isFullscreen && currentSettings.fullscreenAutoHide
                if (shouldHideFs) {
                    mainHandler.post { stopLaserMode() }
                }
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        NativePetBridge.nativeSetFullscreenHidden(engineHandle, shouldHideFs)
                    }
                }
            }
        )
        keyboardProbe = probe
        windowManager.addView(probe, probe.createLayoutParams())
    }

    private fun initShakeAndNotifications() {
        shakeDetector = ShakeDetector(this) {
            if (!currentSettings.shakeReaction) return@ShakeDetector
            renderHandler?.post {
                if (engineHandle != 0L) {
                    NativePetBridge.nativeOnShake(engineHandle)
                }
            }
        }
        scope.launch {
            PetNotificationListener.notificationPing.collect {
                if (!currentSettings.notifReaction) return@collect
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        NativePetBridge.nativeOnNotification(engineHandle)
                    }
                }
            }
        }
    }

    private fun capBufferSize(w: Int, h: Int, maxDim: Int): Pair<Int, Int> {
        val maxSide = maxOf(w, h).coerceAtLeast(1)
        if (maxSide <= maxDim) return w.coerceAtLeast(1) to h.coerceAtLeast(1)
        val ratio = maxDim.toFloat() / maxSide.toFloat()
        return (w * ratio).roundToInt().coerceAtLeast(64) to (h * ratio).roundToInt().coerceAtLeast(64)
    }

    private fun handlePetTouch(event: MotionEvent): Boolean {
        val density = resources.displayMetrics.density.coerceAtLeast(1f)
        val rawXDp = event.rawX / density
        val rawYDp = event.rawY / density
        val nowMs = SystemClock.uptimeMillis()

        return when (event.actionMasked) {
            MotionEvent.ACTION_OUTSIDE -> {
                // On Android 12+, InputDispatcher strips ACTION_OUTSIDE local coords to (0, 0),
                // making event.rawX/rawY equal the hitbox window's own top-left corner!
                // Only treat as real target coordinates when event.x/event.y are genuinely non-zero.
                val hasRealLocal = abs(event.x) > 0.5f || abs(event.y) > 0.5f
                val targetXDp = if (hasRealLocal) rawXDp else 0f
                val targetYDp = if (hasRealLocal) rawYDp else 0f
                android.util.Log.i(
                    "PocketPawsTouch",
                    "OUTSIDE local=(${event.x},${event.y}) raw=(${event.rawX},${event.rawY}) real=$hasRealLocal"
                )
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        NativePetBridge.nativeOnOutsideTouchAt(engineHandle, targetXDp, targetYDp)
                    }
                }
                false
            }
            MotionEvent.ACTION_DOWN -> {
                downRawX = event.rawX
                downRawY = event.rawY
                prevRawX = event.rawX
                prevRawY = event.rawY
                lastTouchTimeMs = nowMs
                rubDistancePx = 0f
                lastDirX = 0f
                lastDirY = 0f
                rubReversals = 0
                isDragging = false
                isPetting = false
                longPressTriggered = false
                mainHandler.removeCallbacks(longPressRunnable)
                // Deliberate stationary hold (~900ms) opens Laser Mode so quick press-hold-drag never gets hijacked
                mainHandler.postDelayed(longPressRunnable, 900L)
                true
            }
            MotionEvent.ACTION_MOVE -> {
                if (longPressTriggered) return true
                val distFromDown = kotlin.math.hypot(
                    (event.rawX - downRawX).toDouble(),
                    (event.rawY - downRawY).toDouble()
                ).toFloat()
                val stepDx = event.rawX - prevRawX
                val stepDy = event.rawY - prevRawY
                val stepDist = kotlin.math.hypot(stepDx.toDouble(), stepDy.toDouble()).toFloat()
                prevRawX = event.rawX
                prevRawY = event.rawY

                if (distFromDown > 12f * density) {
                    mainHandler.removeCallbacks(longPressRunnable)
                }

                if (!isDragging && !isPetting) {
                    rubDistancePx += stepDist
                    if (abs(stepDx) > 3f) {
                        val dirX = if (stepDx > 0f) 1f else -1f
                        if (lastDirX != 0f && dirX != lastDirX) rubReversals += 1
                        lastDirX = dirX
                    }
                    if (abs(stepDy) > 3f) {
                        val dirY = if (stepDy > 0f) 1f else -1f
                        if (lastDirY != 0f && dirY != lastDirY) rubReversals += 1
                        lastDirY = dirY
                    }

                    val dragStartDistPx = 16f * density
                    val petStayRadiusPx = 56f * density

                    if (rubReversals >= 1 && distFromDown <= petStayRadiusPx) {
                        // Back-and-forth gentle rub over the pet -> Petting (elus)!
                        isPetting = true
                        rubDistancePx = 0f
                        renderHandler?.post {
                            if (engineHandle != 0L) {
                                NativePetBridge.nativeOnPetStroke(engineHandle)
                            }
                        }
                    } else if (distFromDown >= dragStartDistPx) {
                        // Press + slide in one direction -> Move & Toss (tap tahan geser)!
                        isDragging = true
                        renderHandler?.post {
                            if (engineHandle != 0L) {
                                NativePetBridge.nativeOnDragStart(engineHandle, rawXDp, rawYDp)
                            }
                        }
                    }
                } else if (isPetting) {
                    rubDistancePx += stepDist
                    if (rubDistancePx >= 18f * density) {
                        rubDistancePx = 0f
                        renderHandler?.post {
                            if (engineHandle != 0L) {
                                NativePetBridge.nativeOnPetStroke(engineHandle)
                            }
                        }
                    }
                } else if (isDragging) {
                    val dt = ((nowMs - lastTouchTimeMs).coerceAtLeast(4L)) / 1000f
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeOnDragMove(engineHandle, rawXDp, rawYDp, dt)
                        }
                    }
                }
                lastTouchTimeMs = nowMs
                true
            }
            MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                mainHandler.removeCallbacks(longPressRunnable)
                val wasDragging = isDragging
                val wasPetting = isPetting
                val wasLongPress = longPressTriggered
                isDragging = false
                isPetting = false
                longPressTriggered = false
                if (wasLongPress) {
                    return true
                }
                if (wasPetting) {
                    return true
                }
                if (!wasDragging && event.actionMasked == MotionEvent.ACTION_UP) {
                    val nowUp = SystemClock.uptimeMillis()
                    if (nowUp - lastTapUpMs <= 480L) {
                        lastTapUpMs = 0L
                        renderHandler?.post {
                            if (engineHandle != 0L) {
                                NativePetBridge.nativeOnDoubleTap(engineHandle)
                            }
                        }
                        return true
                    }
                    lastTapUpMs = nowUp
                }
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        if (wasDragging) {
                            NativePetBridge.nativeOnDragEnd(engineHandle)
                        } else {
                            NativePetBridge.nativeOnTap(engineHandle)
                        }
                    }
                }
                true
            }
            else -> false
        }
    }

    private fun stepAndRenderOnWorker(frameTimeNanos: Long) {
        if (!screenOn || engineHandle == 0L) return

        val now = if (frameTimeNanos > 0L) frameTimeNanos else SystemClock.elapsedRealtimeNanos()
        val dt = if (lastSimNanos == 0L) {
            0.016f
        } else {
            ((now - lastSimNanos) / 1_000_000_000f).coerceIn(0.004f, 0.05f)
        }
        lastSimNanos = now

        val out = NativePetBridge.nativeStepAndRender(engineHandle, dt)
        if (out.size < 7) return

        val winX = out[0]
        val winY = out[1]
        val winW = out[2].roundToInt().coerceAtLeast(64)
        val winH = out[3].roundToInt().coerceAtLeast(64)
        val alpha = out[4].coerceIn(0f, 1f)
        val cue = out[5].roundToInt()
        val recFps = out[6].coerceIn(10f, 60f)

        // 60 FPS -> ~0ns throttle (every VSync); lower FPS -> gentle throttle when sleeping/hidden
        targetMinIntervalNs = if (recFps >= 55f) 0L else (1_000_000_000L / recFps.toLong())

        if (cue != NativePetBridge.SOUND_NONE) {
            soundPlayer.playCue(cue, currentAnimal, currentSettings.smartSounds, currentSettings.soundVolume)
        }

        mainHandler.post {
            applyVisualTransformOnMain(winX, winY, winW, winH, alpha)
        }
    }

    private fun applyVisualTransformOnMain(
        winX: Float,
        winY: Float,
        winW: Int,
        winH: Int,
        alpha: Float
    ) {
        val tv = textureView ?: return
        val tvParams = textureViewParams ?: return

        val nx = winX.roundToInt()
        val ny = winY.roundToInt()
        val hidden = alpha < 0.05f
        val userOpacity = currentSettings.petOpacity.coerceIn(0.5f, 1.0f)
        val wantSolid = !hidden && userOpacity >= 0.99f
        val effAlpha = if (hidden) 0f else (alpha * userOpacity).coerceIn(0f, 1.0f)

        val targetVis = if (hidden) View.INVISIBLE else View.VISIBLE
        if (tv.visibility != targetVis) {
            tv.visibility = targetVis
        }

        val sizeChanged = winW != lastCanvasW || winH != lastCanvasH
        val posChanged = nx != lastWinX || ny != lastWinY
        val alphaChanged = abs(effAlpha - lastAppliedAlpha) >= 0.015f || (effAlpha == 0f && lastAppliedAlpha != 0f)
        val touchableChanged = wantSolid != lastTvTouchable

        if (sizeChanged || posChanged || alphaChanged || touchableChanged) {
            tvParams.x = nx
            tvParams.y = ny
            tvParams.width = winW
            tvParams.height = winH
            tvParams.alpha = effAlpha
            if (wantSolid) {
                tvParams.flags = tvParams.flags and WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE.inv()
            } else {
                tvParams.flags = tvParams.flags or WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
            }
            lastWinX = nx
            lastWinY = ny
            lastCanvasW = winW
            lastCanvasH = winH
            lastAppliedAlpha = effAlpha
            lastTvTouchable = wantSolid
            runCatching { windowManager.updateViewLayout(tv, tvParams) }

            if (sizeChanged) {
                tv.surfaceTexture?.let { st ->
                    val (bw, bh) = capBufferSize(winW, winH, 768)
                    st.setDefaultBufferSize(bw, bh)
                    renderHandler?.post {
                        if (engineHandle != 0L) {
                            NativePetBridge.nativeResizeSurface(engineHandle, bw, bh)
                        }
                    }
                }
            }
        }

        // Update tiny invisible touch hitbox lazily (never during active drag, max ~6 Hz)
        val hitbox = touchHitboxView ?: return
        val params = touchHitboxParams ?: return
        val nowMs = SystemClock.uptimeMillis()

        val targetHitVis = if (hidden) View.INVISIBLE else View.VISIBLE
        if (hitbox.visibility != targetHitVis) {
            hitbox.visibility = targetHitVis
        }

        val nonTouchableFlag = WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE
        val currentlyUntouchable = (params.flags and nonTouchableFlag) != 0
        val flagsChanged = hidden != currentlyUntouchable

        val targetHitX = (winX + (winW - params.width) * 0.5f).roundToInt()
        val rawHitY = (winY + (winH - params.height) * 0.55f).roundToInt()
        // Never allow the touch hitbox to overlap the keyboard or its paste/settings toolbar!
        val kbLimitPx = activeKeyboardTopPx
        val targetHitY = if (kbLimitPx < Int.MAX_VALUE) {
            minOf(rawHitY, (kbLimitPx - params.height - 8).coerceAtLeast(0))
        } else {
            rawHitY
        }
        val movedEnough = abs(targetHitX - lastHitboxX) > 28 || abs(targetHitY - lastHitboxY) > 28

        if (flagsChanged || (!isDragging && !hidden && movedEnough && nowMs - lastHitboxUpdateMs >= 160L)) {
            if (flagsChanged) {
                params.flags = if (hidden) {
                    params.flags or nonTouchableFlag
                } else {
                    params.flags and nonTouchableFlag.inv()
                }
            }
            params.x = targetHitX
            params.y = targetHitY
            lastHitboxX = targetHitX
            lastHitboxY = targetHitY
            lastHitboxUpdateMs = nowMs
            runCatching { windowManager.updateViewLayout(hitbox, params) }
        }
    }

    private fun applyStyleToEngine(handle: Long, settings: PetSettings) {
        val appliedCustom = settings.customStyleJson.isNotBlank() &&
            NativePetBridge.nativeSetStyleJson(handle, settings.customStyleJson)
        if (!appliedCustom) {
            NativePetBridge.nativeSetStyleId(handle, settings.styleId)
        }
    }

    private fun observeSettings() {
        scope.launch {
            prefs.settingsFlow.collect { settings ->
                currentSettings = settings
                currentAnimal = resolveAnimal(settings)

                if (settings.shakeReaction && screenOn) {
                    shakeDetector?.start()
                } else {
                    shakeDetector?.stop()
                }

                val hideFs = isFullscreenNow && settings.fullscreenAutoHide
                renderHandler?.post {
                    if (engineHandle != 0L) {
                        applyStyleToEngine(engineHandle, settings)
                        NativePetBridge.nativeSetPetSize(engineHandle, settings.petSize)
                        NativePetBridge.nativeSetKeyboardMode(engineHandle, settings.keyboardMode)
                        NativePetBridge.nativeSetAutoRoaming(engineHandle, settings.autoRoaming)
                        NativePetBridge.nativeSetToy(engineHandle, settings.toy)
                        NativePetBridge.nativeSetPower(engineHandle, settings.power)
                        NativePetBridge.nativeSetPowerColor(engineHandle, settings.powerColor)
                        NativePetBridge.nativeSetFullscreenHidden(engineHandle, hideFs)
                        NativePetBridge.nativeSetUserHidden(engineHandle, settings.petHidden)
                    }
                }
                updateNotification(settings.petHidden)
            }
        }
    }

    private fun resolveAnimal(settings: PetSettings): String {
        if (settings.customStyleJson.isNotBlank()) {
            val fromJson = runCatching {
                org.json.JSONObject(settings.customStyleJson).optString("animal", "")
            }.getOrDefault("")
            if (fromJson.isNotBlank()) return fromJson
        }
        return styleAnimalMap[settings.styleId] ?: "cat"
    }

    private fun registerReceivers() {
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_SCREEN_OFF)
            addAction(Intent.ACTION_SCREEN_ON)
            addAction(Intent.ACTION_BATTERY_CHANGED)
        }
        ContextCompat.registerReceiver(this, systemReceiver, filter, ContextCompat.RECEIVER_NOT_EXPORTED)
    }

    private fun createNotificationChannel() {
        val nm = getSystemService(NotificationManager::class.java)
        val channel = NotificationChannel(
            CHANNEL_ID,
            getString(R.string.notif_channel_name),
            NotificationManager.IMPORTANCE_LOW
        ).apply {
            description = getString(R.string.notif_channel_desc)
            setShowBadge(false)
        }
        nm.createNotificationChannel(channel)
    }

    private fun buildNotification(hidden: Boolean): Notification {
        val openAppIntent = PendingIntent.getActivity(
            this,
            0,
            Intent(this, MainActivity::class.java),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT
        )

        return NotificationCompat.Builder(this, CHANNEL_ID)
            .setSmallIcon(R.drawable.ic_paw_tile)
            .setContentTitle(getString(R.string.notif_title))
            .setOngoing(true)
            .setSilent(true)
            .setContentIntent(openAppIntent)
            .build()
    }

    private fun startAsForeground(hidden: Boolean) {
        val notif = buildNotification(hidden)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
            startForeground(
                NOTIFICATION_ID,
                notif,
                ServiceInfo.FOREGROUND_SERVICE_TYPE_SPECIAL_USE
            )
        } else {
            startForeground(NOTIFICATION_ID, notif)
        }
    }

    private fun updateNotification(hidden: Boolean) {
        val nm = getSystemService(NotificationManager::class.java)
        nm.notify(NOTIFICATION_ID, buildNotification(hidden))
    }
}
