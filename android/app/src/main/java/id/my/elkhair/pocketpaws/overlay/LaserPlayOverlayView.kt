package id.my.elkhair.pocketpaws.overlay

import android.content.Context
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Paint
import android.graphics.PixelFormat
import android.graphics.RadialGradient
import android.graphics.Shader
import android.graphics.drawable.GradientDrawable
import android.os.Handler
import android.os.Looper
import android.util.TypedValue
import android.view.Gravity
import android.view.MotionEvent
import android.view.View
import android.view.WindowManager
import android.widget.FrameLayout
import android.widget.TextView
import id.my.elkhair.pocketpaws.R
import kotlin.math.roundToInt

/**
 * Full-screen transparent Laser Pointer playground (100% Google Play compliant).
 * Activated by double-tapping the pet or tapping "Laser Play" in Studio.
 * Tracks exact (x, y) finger taps/drags with a glowing red laser dot so the pet
 * sprints straight to your finger just like chasing a real laser pointer.
 */
class LaserPlayOverlayView(
    context: Context,
    private val onLaserPoint: (xDp: Float, yDp: Float) -> Unit,
    private val onExit: () -> Unit
) : FrameLayout(context) {

    private val handler = Handler(Looper.getMainLooper())
    private val autoExitRunnable = Runnable { onExit() }
    private val dotView = LaserDotCanvas(context)

    init {
        val density = resources.displayMetrics.density.coerceAtLeast(1f)

        addView(
            dotView,
            LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT)
        )

        val exitPill = TextView(context).apply {
            text = context.getString(R.string.laser_exit_pill)
            setTextColor(Color.WHITE)
            setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
            val padH = (16 * density).roundToInt()
            val padV = (8 * density).roundToInt()
            setPadding(padH, padV, padH, padV)
            background = GradientDrawable().apply {
                setColor(0xD9E86343.toInt())
                cornerRadius = 999f
            }
            elevation = 6 * density
            setOnClickListener { onExit() }
        }

        val pillParams = LayoutParams(
            LayoutParams.WRAP_CONTENT,
            LayoutParams.WRAP_CONTENT,
            Gravity.TOP or Gravity.CENTER_HORIZONTAL
        ).apply {
            topMargin = (48 * density).roundToInt()
        }
        addView(exitPill, pillParams)

        dotView.setOnTouchListener { _, event ->
            val d = resources.displayMetrics.density.coerceAtLeast(1f)
            when (event.actionMasked) {
                MotionEvent.ACTION_DOWN, MotionEvent.ACTION_MOVE -> {
                    resetAutoExit()
                    dotView.setLaserPosition(event.x, event.y, true)
                    onLaserPoint(event.rawX / d, event.rawY / d)
                    true
                }
                MotionEvent.ACTION_UP, MotionEvent.ACTION_CANCEL -> {
                    resetAutoExit()
                    dotView.fadeOutSoon()
                    true
                }
                else -> false
            }
        }
    }

    override fun onAttachedToWindow() {
        super.onAttachedToWindow()
        resetAutoExit()
    }

    override fun onDetachedFromWindow() {
        handler.removeCallbacks(autoExitRunnable)
        super.onDetachedFromWindow()
    }

    private fun resetAutoExit() {
        handler.removeCallbacks(autoExitRunnable)
        handler.postDelayed(autoExitRunnable, 8_000L)
    }

    fun createLayoutParams(): WindowManager.LayoutParams {
        return WindowManager.LayoutParams(
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.MATCH_PARENT,
            WindowManager.LayoutParams.TYPE_APPLICATION_OVERLAY,
            WindowManager.LayoutParams.FLAG_NOT_FOCUSABLE or
                WindowManager.LayoutParams.FLAG_LAYOUT_IN_SCREEN,
            PixelFormat.TRANSLUCENT
        ).apply {
            gravity = Gravity.TOP or Gravity.START
        }
    }

    private class LaserDotCanvas(context: Context) : View(context) {
        private val density = resources.displayMetrics.density.coerceAtLeast(1f)
        private val corePaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0xFFFF2B2B.toInt()
            style = Paint.Style.FILL
        }
        private val centerPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
            color = 0xFFFFD6D6.toInt()
            style = Paint.Style.FILL
        }
        private val glowPaint = Paint(Paint.ANTI_ALIAS_FLAG)
        private val hideHandler = Handler(Looper.getMainLooper())
        private val hideRunnable = Runnable {
            showDot = false
            invalidate()
        }

        private var dotX = -100f
        private var dotY = -100f
        private var showDot = false

        fun setLaserPosition(x: Float, y: Float, visible: Boolean) {
            hideHandler.removeCallbacks(hideRunnable)
            dotX = x
            dotY = y
            showDot = visible
            invalidate()
        }

        fun fadeOutSoon() {
            hideHandler.removeCallbacks(hideRunnable)
            hideHandler.postDelayed(hideRunnable, 550L)
        }

        override fun onDraw(canvas: Canvas) {
            super.onDraw(canvas)
            if (!showDot) return
            val glowR = 24f * density
            glowPaint.shader = RadialGradient(
                dotX,
                dotY,
                glowR,
                intArrayOf(0xAAFF2B2B.toInt(), 0x33FF2B2B, 0x00FF2B2B),
                floatArrayOf(0f, 0.45f, 1f),
                Shader.TileMode.CLAMP
            )
            canvas.drawCircle(dotX, dotY, glowR, glowPaint)
            canvas.drawCircle(dotX, dotY, 6.5f * density, corePaint)
            canvas.drawCircle(dotX, dotY, 2.8f * density, centerPaint)
        }
    }
}
