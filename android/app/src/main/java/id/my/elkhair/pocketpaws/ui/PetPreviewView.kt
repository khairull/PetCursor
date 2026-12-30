package id.my.elkhair.pocketpaws.ui

import android.graphics.SurfaceTexture
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.Surface
import android.view.TextureView
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import kotlin.math.abs
import kotlin.math.hypot
import kotlin.math.roundToInt

@Composable
fun PetPreviewView(
    styleId: String,
    customStyleJson: String,
    toy: String,
    power: String,
    powerColor: String,
    petSize: Float,
    resetOrbitTrigger: Int = 0,
    previewAction: String = "",
    previewActionTrigger: Int = 0,
    modifier: Modifier = Modifier,
    onPetTapped: () -> Unit = {},
    onPetStroked: () -> Unit = {},
    onPetDoubleTapped: () -> Unit = {},
    onOrbitChanged: (Boolean) -> Unit = {},
    onPinchZoom: (Float) -> Unit = {},
    onSoundCue: (Int) -> Unit = {}
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val nativeReady = remember { NativePetBridge.ensureLoaded() }
    val holder = remember { PreviewController() }
    val currentOnTapped by rememberUpdatedState(onPetTapped)
    val currentOnStroked by rememberUpdatedState(onPetStroked)
    val currentOnDoubleTapped by rememberUpdatedState(onPetDoubleTapped)
    val currentOnOrbitChanged by rememberUpdatedState(onOrbitChanged)
    val currentOnPinchZoom by rememberUpdatedState(onPinchZoom)
    val currentOnSoundCue by rememberUpdatedState(onSoundCue)

    LaunchedEffect(Unit) {
        holder.onSoundCue = { cue -> currentOnSoundCue(cue) }
    }

    LaunchedEffect(resetOrbitTrigger) {
        if (resetOrbitTrigger > 0 && nativeReady) {
            holder.resetOrbit()
        }
    }

    LaunchedEffect(previewActionTrigger) {
        if (previewActionTrigger > 0 && previewAction.isNotBlank() && nativeReady) {
            holder.triggerAction(previewAction)
        }
    }

    LaunchedEffect(styleId, customStyleJson, toy, power, powerColor, petSize, nativeReady) {
        if (nativeReady) {
            holder.updateStyle(styleId, customStyleJson, toy, power, powerColor, petSize)
        }
    }

    // CRITICAL: Pause Studio preview immediately when leaving MainActivity (Home / other apps)
    // so it never competes with PetOverlayService for GPU or CPU!
    DisposableEffect(lifecycleOwner) {
        val observer = LifecycleEventObserver { _, event ->
            when (event) {
                Lifecycle.Event.ON_RESUME -> holder.setResumed(true)
                Lifecycle.Event.ON_PAUSE -> holder.setResumed(false)
                else -> Unit
            }
        }
        lifecycleOwner.lifecycle.addObserver(observer)
        onDispose {
            lifecycleOwner.lifecycle.removeObserver(observer)
            holder.release()
        }
    }

    AndroidView(
        modifier = modifier,
        factory = {
            TextureView(context).apply {
                isOpaque = false
                val density = resources.displayMetrics.density.coerceAtLeast(1f)
                var downX = 0f
                var downY = 0f
                var prevX = 0f
                var prevY = 0f
                var isOrbiting = false
                var isPinching = false
                var lastTapUpMs = 0L

                val scaleDetector = ScaleGestureDetector(
                    context,
                    object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
                        override fun onScaleBegin(detector: ScaleGestureDetector): Boolean {
                            isPinching = true
                            isOrbiting = false
                            return true
                        }

                        override fun onScale(detector: ScaleGestureDetector): Boolean {
                            val factor = detector.scaleFactor
                            if (factor.isFinite() && factor > 0.5f && factor < 2.0f) {
                                currentOnPinchZoom(factor)
                            }
                            return true
                        }
                    }
                )

                setOnTouchListener { v, event ->
                    scaleDetector.onTouchEvent(event)
                    if (event.pointerCount >= 2 || scaleDetector.isInProgress) {
                        if (!isPinching) {
                            isPinching = true
                            isOrbiting = false
                        }
                        v.parent?.requestDisallowInterceptTouchEvent(true)
                        return@setOnTouchListener true
                    }
                    when (event.actionMasked) {
                        MotionEvent.ACTION_DOWN -> {
                            downX = event.x
                            downY = event.y
                            prevX = event.x
                            prevY = event.y
                            isOrbiting = false
                            isPinching = false
                            v.parent?.requestDisallowInterceptTouchEvent(true)
                            true
                        }
                        MotionEvent.ACTION_MOVE -> {
                            if (isPinching) return@setOnTouchListener true
                            val totalDist = hypot(
                                (event.x - downX).toDouble(),
                                (event.y - downY).toDouble()
                            ).toFloat()
                            val stepDx = event.x - prevX
                            val stepDy = event.y - prevY
                            prevX = event.x
                            prevY = event.y

                            if (!isOrbiting && totalDist >= 7f * density) {
                                isOrbiting = true
                                currentOnOrbitChanged(true)
                            }
                            if (isOrbiting) {
                                // Smooth 1:1 360-degree turntable yaw + up/down tilt pitch!
                                val deltaYaw = (stepDx / density) * 0.0135f
                                val deltaPitch = (stepDy / density) * 0.0105f
                                holder.orbit(deltaYaw, deltaPitch)
                            }
                            true
                        }
                        MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                            v.parent?.requestDisallowInterceptTouchEvent(false)
                            val wasOrbiting = isOrbiting
                            val wasPinching = isPinching
                            isOrbiting = false
                            isPinching = false

                            if (wasPinching || wasOrbiting) {
                                return@setOnTouchListener true
                            }
                            if (event.actionMasked == MotionEvent.ACTION_UP) {
                                val nowUp = SystemClock.uptimeMillis()
                                if (nowUp - lastTapUpMs <= 480L) {
                                    lastTapUpMs = 0L
                                    holder.onDoubleTap()
                                    currentOnDoubleTapped()
                                } else {
                                    lastTapUpMs = nowUp
                                    holder.onTap()
                                    currentOnTapped()
                                }
                            }
                            true
                        }
                        else -> false
                    }
                }
                surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                    override fun onSurfaceTextureAvailable(st: SurfaceTexture, width: Int, height: Int) {
                        if (!nativeReady) return
                        val (bw, bh) = capBufferSize(width, height, 1024)
                        st.setDefaultBufferSize(bw, bh)
                        val densityPx = resources.displayMetrics.density.coerceAtLeast(1f)
                        holder.attach(st, bw, bh, densityPx, styleId, customStyleJson, toy, power, powerColor, petSize)
                    }

                    override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, width: Int, height: Int) {
                        val (bw, bh) = capBufferSize(width, height, 1024)
                        st.setDefaultBufferSize(bw, bh)
                        holder.resize(bw, bh)
                    }

                    override fun onSurfaceTextureDestroyed(st: SurfaceTexture): Boolean {
                        holder.detach()
                        return true
                    }

                    override fun onSurfaceTextureUpdated(st: SurfaceTexture) = Unit
                }
            }
        }
    )
}

private fun capBufferSize(w: Int, h: Int, maxDim: Int): Pair<Int, Int> {
    val maxSide = maxOf(w, h).coerceAtLeast(1)
    if (maxSide <= maxDim) return w.coerceAtLeast(1) to h.coerceAtLeast(1)
    val ratio = maxDim.toFloat() / maxSide.toFloat()
    return (w * ratio).roundToInt().coerceAtLeast(64) to (h * ratio).roundToInt().coerceAtLeast(64)
}

private class PreviewController {
    private val workerThread = HandlerThread("StudioPreviewThread").apply { start() }
    private val workerHandler = Handler(workerThread.looper)

    private var engineHandle: Long = 0L
    private var surface: Surface? = null
    private var lastNanos: Long = 0L
    @Volatile
    private var surfaceAttached = false
    @Volatile
    private var resumed = true
    @Volatile
    var onSoundCue: (Int) -> Unit = {}

    private val tick = object : Runnable {
        override fun run() {
            if (!surfaceAttached || !resumed || engineHandle == 0L) return
            val now = SystemClock.elapsedRealtimeNanos()
            val dt = ((now - lastNanos) / 1_000_000_000f).coerceIn(0.004f, 0.05f)
            lastNanos = now
            val out = NativePetBridge.nativeStepAndRender(engineHandle, dt)
            if (out.size >= 6) {
                val cue = out[5].roundToInt()
                if (cue != NativePetBridge.SOUND_NONE) {
                    onSoundCue(cue)
                }
            }
            workerHandler.postDelayed(this, 24L)
        }
    }

    fun setResumed(isResumed: Boolean) {
        resumed = isResumed
        workerHandler.post {
            workerHandler.removeCallbacks(tick)
            if (resumed && surfaceAttached && engineHandle != 0L) {
                lastNanos = SystemClock.elapsedRealtimeNanos()
                workerHandler.post(tick)
            }
        }
    }

    fun attach(
        st: SurfaceTexture,
        width: Int,
        height: Int,
        density: Float,
        styleId: String,
        customStyleJson: String,
        toy: String,
        power: String,
        powerColor: String,
        petSize: Float
    ) {
        workerHandler.post {
            detachLocked()
            if (engineHandle == 0L) {
                engineHandle = NativePetBridge.nativeCreateEngine(
                    screenWDp = width / density,
                    screenHDp = height / density,
                    density = density,
                    previewMode = true
                )
            }
            applyStyleLocked(styleId, customStyleJson)
            NativePetBridge.nativeSetToy(engineHandle, toy)
            NativePetBridge.nativeSetPower(engineHandle, power)
            NativePetBridge.nativeSetPowerColor(engineHandle, powerColor)
            NativePetBridge.nativeSetPetSize(engineHandle, petSize)
            val s = Surface(st)
            surface = s
            NativePetBridge.nativeAttachSurface(engineHandle, s, width, height)
            surfaceAttached = true
            lastNanos = SystemClock.elapsedRealtimeNanos()
            if (resumed) {
                workerHandler.post(tick)
            }
        }
    }

    fun resize(width: Int, height: Int) {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeResizeSurface(engineHandle, width, height)
            }
        }
    }

    fun updateStyle(
        styleId: String,
        customStyleJson: String,
        toy: String,
        power: String,
        powerColor: String,
        petSize: Float
    ) {
        workerHandler.post {
            if (engineHandle != 0L) {
                applyStyleLocked(styleId, customStyleJson)
                NativePetBridge.nativeSetToy(engineHandle, toy)
                NativePetBridge.nativeSetPower(engineHandle, power)
                NativePetBridge.nativeSetPowerColor(engineHandle, powerColor)
                NativePetBridge.nativeSetPetSize(engineHandle, petSize)
            }
        }
    }

    private fun applyStyleLocked(styleId: String, customStyleJson: String) {
        val appliedCustom = customStyleJson.isNotBlank() &&
            NativePetBridge.nativeSetStyleJson(engineHandle, customStyleJson)
        if (!appliedCustom) {
            NativePetBridge.nativeSetStyleId(engineHandle, styleId)
        }
    }

    fun onTap() {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeOnTap(engineHandle)
            }
        }
    }

    fun onPetStroke() {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeOnPetStroke(engineHandle)
            }
        }
    }

    fun onDoubleTap() {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeOnDoubleTap(engineHandle)
            }
        }
    }

    fun orbit(deltaYaw: Float, deltaPitch: Float) {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeOrbitPreview(engineHandle, deltaYaw, deltaPitch)
            }
        }
    }

    fun resetOrbit() {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeResetPreviewOrbit(engineHandle)
            }
        }
    }

    fun triggerAction(action: String) {
        workerHandler.post {
            if (engineHandle != 0L) {
                NativePetBridge.nativeTriggerPreviewAction(engineHandle, action)
            }
        }
    }

    fun detach() {
        workerHandler.post { detachLocked() }
    }

    private fun detachLocked() {
        surfaceAttached = false
        workerHandler.removeCallbacks(tick)
        if (engineHandle != 0L) {
            NativePetBridge.nativeDetachSurface(engineHandle)
        }
        surface?.release()
        surface = null
    }

    fun release() {
        workerHandler.post {
            detachLocked()
            if (engineHandle != 0L) {
                NativePetBridge.nativeDestroyEngine(engineHandle)
                engineHandle = 0L
            }
            workerThread.quitSafely()
        }
    }
}
