package id.my.elkhair.pocketpaws.ui

import android.graphics.SurfaceTexture
import android.os.Handler
import android.os.HandlerThread
import android.os.SystemClock
import android.view.Surface
import android.view.TextureView
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.viewinterop.AndroidView
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleEventObserver
import androidx.lifecycle.compose.LocalLifecycleOwner
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import kotlin.math.roundToInt

@Composable
fun PetPreviewView(
    styleId: String,
    customStyleJson: String,
    toy: String,
    power: String,
    petSize: Float,
    modifier: Modifier = Modifier,
    onPetTapped: () -> Unit = {}
) {
    val context = LocalContext.current
    val lifecycleOwner = LocalLifecycleOwner.current
    val nativeReady = remember { NativePetBridge.ensureLoaded() }
    val holder = remember { PreviewController() }

    LaunchedEffect(styleId, customStyleJson, toy, power, petSize, nativeReady) {
        if (nativeReady) {
            holder.updateStyle(styleId, customStyleJson, toy, power, petSize)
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
                setOnClickListener {
                    holder.onTap()
                    onPetTapped()
                }
                surfaceTextureListener = object : TextureView.SurfaceTextureListener {
                    override fun onSurfaceTextureAvailable(st: SurfaceTexture, width: Int, height: Int) {
                        if (!nativeReady) return
                        val (bw, bh) = capBufferSize(width, height, 768)
                        st.setDefaultBufferSize(bw, bh)
                        val density = resources.displayMetrics.density.coerceAtLeast(1f)
                        holder.attach(st, bw, bh, density, styleId, customStyleJson, toy, power, petSize)
                    }

                    override fun onSurfaceTextureSizeChanged(st: SurfaceTexture, width: Int, height: Int) {
                        val (bw, bh) = capBufferSize(width, height, 768)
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

    private val tick = object : Runnable {
        override fun run() {
            if (!surfaceAttached || !resumed || engineHandle == 0L) return
            val now = SystemClock.elapsedRealtimeNanos()
            val dt = ((now - lastNanos) / 1_000_000_000f).coerceIn(0.004f, 0.05f)
            lastNanos = now
            NativePetBridge.nativeStepAndRender(engineHandle, dt)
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
        petSize: Float
    ) {
        workerHandler.post {
            if (engineHandle != 0L) {
                applyStyleLocked(styleId, customStyleJson)
                NativePetBridge.nativeSetToy(engineHandle, toy)
                NativePetBridge.nativeSetPower(engineHandle, power)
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
