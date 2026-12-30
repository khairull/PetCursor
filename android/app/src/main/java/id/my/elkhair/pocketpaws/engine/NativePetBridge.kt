package id.my.elkhair.pocketpaws.engine

import android.view.Surface

object NativePetBridge {
    @Volatile
    private var loaded = false

    fun ensureLoaded(): Boolean {
        if (loaded) return true
        return synchronized(this) {
            if (!loaded) {
                try {
                    System.loadLibrary("pocket_paws_jni")
                    nativeInitLogging()
                    loaded = true
                } catch (_: UnsatisfiedLinkError) {
                    return@synchronized false
                }
            }
            loaded
        }
    }

    const val KEYBOARD_MODE_SIT = 0
    const val KEYBOARD_MODE_HIDE = 1

    const val SOUND_NONE = 0
    const val SOUND_TAP = 1
    const val SOUND_PURR = 2
    const val SOUND_FALL = 3
    const val SOUND_MEOW = 4
    const val SOUND_ROLL = 5
    const val SOUND_DIZZY = 6

    external fun nativeInitLogging()

    external fun nativeCreateEngine(
        screenWDp: Float,
        screenHDp: Float,
        density: Float,
        previewMode: Boolean
    ): Long

    external fun nativeDestroyEngine(handle: Long)

    external fun nativeAttachSurface(
        handle: Long,
        surface: Surface,
        width: Int,
        height: Int
    ): Boolean

    external fun nativeResizeSurface(handle: Long, width: Int, height: Int)

    external fun nativeDetachSurface(handle: Long)

    /**
     * Returns 7 floats: [winX, winY, winW, winH, alpha, soundCueId, recommendedFps]
     */
    external fun nativeStepAndRender(handle: Long, dt: Float): FloatArray

    external fun nativeUpdateScreen(
        handle: Long,
        screenWDp: Float,
        screenHDp: Float,
        density: Float,
        topInsetDp: Float,
        bottomInsetDp: Float
    )

    external fun nativeSetKeyboard(
        handle: Long,
        visible: Boolean,
        keyboardTopDp: Float,
        isLandscape: Boolean
    )

    external fun nativeSetKeyboardMode(handle: Long, mode: Int)

    external fun nativeSetUserHidden(handle: Long, hidden: Boolean)

    external fun nativeSetAutoRoaming(handle: Long, enabled: Boolean)

    external fun nativeOnScreenOn(handle: Long)

    external fun nativeOnLaserTarget(handle: Long, xDp: Float, yDp: Float)

    external fun nativeSetFullscreenHidden(handle: Long, hidden: Boolean)

    external fun nativeSetToy(handle: Long, toy: String)

    external fun nativeSetPower(handle: Long, power: String)

    external fun nativeSetPowerColor(handle: Long, hex: String)

    external fun nativeOnShake(handle: Long)

    external fun nativeOnNotification(handle: Long)

    external fun nativeSetBattery(handle: Long, percent: Int, charging: Boolean)

    external fun nativeOnTap(handle: Long)

    external fun nativeOnDoubleTap(handle: Long)

    external fun nativeOnPetStroke(handle: Long)

    external fun nativeOnOutsideTouch(handle: Long)

    external fun nativeOnOutsideTouchAt(handle: Long, xDp: Float, yDp: Float)

    external fun nativeOnDragStart(handle: Long, xDp: Float, yDp: Float)

    external fun nativeOnDragMove(handle: Long, xDp: Float, yDp: Float, dt: Float)

    external fun nativeOnDragEnd(handle: Long)

    external fun nativeSetPetSize(handle: Long, size: Float)

    external fun nativeOrbitPreview(handle: Long, deltaYaw: Float, deltaPitch: Float)

    external fun nativeResetPreviewOrbit(handle: Long)

    external fun nativeTriggerPreviewAction(handle: Long, action: String)

    external fun nativeSetStyleId(handle: Long, id: String): Boolean

    external fun nativeSetStyleJson(handle: Long, json: String): Boolean

    external fun nativeGetBuiltinsJson(): String

    external fun nativeGetCanvasSize(handle: Long): IntArray
}
