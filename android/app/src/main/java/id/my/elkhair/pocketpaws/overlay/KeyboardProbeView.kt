package id.my.elkhair.pocketpaws.overlay

import android.content.Context
import android.graphics.PixelFormat
import android.graphics.Rect
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.Gravity
import android.view.View
import android.view.WindowInsets
import android.view.WindowManager
import kotlin.math.abs

/**
 * A 1px-wide, non-touchable transparent probe view attached to WindowManager.
 * Explicitly requests `fitInsetsTypes` including `WindowInsets.Type.ime()` (API 30+)
 * so WindowManager shrinks this view and delivers IME insets even when another app
 * (such as Chrome) opens the soft keyboard on Android 11–16.
 */
class KeyboardProbeView(
    context: Context,
    private val windowManager: WindowManager,
    private val onKeyboardChanged: (visible: Boolean, keyboardTopDp: Float, isLandscape: Boolean) -> Unit,
    private val onFullscreenChanged: (isFullscreen: Boolean) -> Unit = {}
) : View(context) {

    private val visibleRect = Rect()
    private val pollHandler = Handler(Looper.getMainLooper())
    private var lastVisible = false
    private var lastTopDp = -1f
    private var lastFullscreen = false
    private var attached = false

    private val pollRunnable = object : Runnable {
        override fun run() {
            if (!attached) return
            checkCurrentMetricsAndHeight()
            pollHandler.postDelayed(this, 250L)
        }
    }

    init {
        setOnApplyWindowInsetsListener { _, insets ->
            reportFromInsets(insets)
            insets
        }
        addOnLayoutChangeListener { _, _, _, _, bottom, _, _, _, oldBottom ->
            if (bottom != oldBottom) {
                checkCurrentMetricsAndHeight()
            }
        }
        viewTreeObserver.addOnGlobalLayoutListener {
            checkCurrentMetricsAndHeight()
        }
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        attached = true
        requestApplyInsets()
        pollHandler.postDelayed(pollRunnable, 250L)
    }

    override fun onDetachedFromWindow() {
        attached = false
        pollHandler.removeCallbacks(pollRunnable)
        super.onDetachedFromWindow()
    }

    fun createLayoutParams(): WindowManager.LayoutParams {
        return WindowManager.LayoutParams(
            1,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_NOT_TOUCHABLE,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
            // Must be 0f so Android 12+ InputDispatcher never treats this 1px probe as an obscuring overlay
            alpha = 0f
            @Suppress("DEPRECATION")
            softInputMode = WindowManager.LayoutParams.SOFT_INPUT_ADJUST_RESIZE
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
                fitInsetsTypes = WindowInsets.Type.statusBars() or
                    WindowInsets.Type.navigationBars() or
                    WindowInsets.Type.ime()
                isFitInsetsIgnoringVisibility = false
            }
        }
    }

    private fun reportFromInsets(insets: WindowInsets) {
        val dm = resources.displayMetrics
        val density = dm.density.coerceAtLeast(1f)
        val screenH = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            windowManager.currentWindowMetrics.bounds.height().toFloat()
        } else {
            dm.heightPixels.toFloat()
        }
        val screenW = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            windowManager.currentWindowMetrics.bounds.width().toFloat()
        } else {
            dm.widthPixels.toFloat()
        }
        val isLandscape = screenW > screenH

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val statusVisible = insets.isVisible(WindowInsets.Type.statusBars())
            val isFullscreen = !statusVisible
            if (isFullscreen != lastFullscreen) {
                lastFullscreen = isFullscreen
                onFullscreenChanged(isFullscreen)
            }
            val imeVisible = insets.isVisible(WindowInsets.Type.ime())
            val imeBottomPx = insets.getInsets(WindowInsets.Type.ime()).bottom
            val viewH = height.toFloat()
            val shrunkPx = if (viewH > 10f) (screenH - viewH) else 0f
            val navBottomPx = insets.getInsets(WindowInsets.Type.navigationBars()).bottom.toFloat()
            val effectiveImePx = maxOf(
                if (imeVisible) imeBottomPx.toFloat() else 0f,
                if (shrunkPx > navBottomPx + (120f * density)) shrunkPx else 0f
            )
            val isOpen = effectiveImePx > (100f * density)
            val keyboardTopDp = ((screenH - effectiveImePx) / density).coerceAtLeast(0f)
            emitIfChanged(isOpen, keyboardTopDp, isLandscape, "insets(imeVis=$imeVisible,imePx=$imeBottomPx,viewH=$height,screenH=${screenH.toInt()})")
        } else {
            checkCurrentMetricsAndHeight()
        }
    }

    private fun checkCurrentMetricsAndHeight() {
        val dm = resources.displayMetrics
        val density = dm.density.coerceAtLeast(1f)

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            val metrics = windowManager.currentWindowMetrics
            val screenH = metrics.bounds.height().toFloat()
            val screenW = metrics.bounds.width().toFloat()
            val isLandscape = screenW > screenH

            val metricsInsets = metrics.windowInsets
            val rootIn = rootWindowInsets
            val statusVisible = (rootIn ?: metricsInsets).isVisible(WindowInsets.Type.statusBars())
            val isFullscreen = !statusVisible
            if (isFullscreen != lastFullscreen) {
                lastFullscreen = isFullscreen
                onFullscreenChanged(isFullscreen)
            }
            val imeVisA = metricsInsets.isVisible(WindowInsets.Type.ime())
            val imePxA = metricsInsets.getInsets(WindowInsets.Type.ime()).bottom
            val imeVisB = rootIn?.isVisible(WindowInsets.Type.ime()) == true
            val imePxB = rootIn?.getInsets(WindowInsets.Type.ime())?.bottom ?: 0
            val navPx = (rootIn ?: metricsInsets).getInsets(WindowInsets.Type.navigationBars()).bottom

            val viewBottom = height.toFloat()
            val shrunkPx = if (viewBottom > 10f) (screenH - viewBottom) else 0f
            val effectiveImePx = maxOf(
                if (imeVisA) imePxA.toFloat() else 0f,
                if (imeVisB) imePxB.toFloat() else 0f,
                if (shrunkPx > navPx + (120f * density)) shrunkPx else 0f
            )
            val isOpen = effectiveImePx > (100f * density)
            val keyboardTopDp = ((screenH - effectiveImePx) / density).coerceAtLeast(0f)
            emitIfChanged(
                isOpen,
                keyboardTopDp,
                isLandscape,
                "poll(imeA=$imeVisA/$imePxA,imeB=$imeVisB/$imePxB,viewH=$height,nav=$navPx,scrH=${screenH.toInt()})"
            )
            return
        }

        val screenH = dm.heightPixels
        val isLandscape = dm.widthPixels > dm.heightPixels
        getWindowVisibleDisplayFrame(visibleRect)
        val occludedPx = screenH - visibleRect.bottom
        val visible = occludedPx > (screenH * 0.15f)
        val keyboardTopDp = (visibleRect.bottom / density).coerceAtLeast(0f)
        emitIfChanged(visible, keyboardTopDp, isLandscape, "legacy(rectBottom=${visibleRect.bottom})")
    }

    private fun emitIfChanged(
        visible: Boolean,
        keyboardTopDp: Float,
        isLandscape: Boolean,
        source: String
    ) {
        if (visible != lastVisible || abs(keyboardTopDp - lastTopDp) > 2f) {
            lastVisible = visible
            lastTopDp = keyboardTopDp
            Log.i("PocketPawsKb", "kb=$visible topDp=$keyboardTopDp land=$isLandscape via $source")
            onKeyboardChanged(visible, keyboardTopDp, isLandscape)
        }
    }
}
