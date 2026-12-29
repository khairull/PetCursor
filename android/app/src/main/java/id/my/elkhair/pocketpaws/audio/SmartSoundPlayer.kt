package id.my.elkhair.pocketpaws.audio

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.SoundPool
import id.my.elkhair.pocketpaws.R
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import kotlin.math.pow

class SmartSoundPlayer(private val context: Context) {
    private val audioManager = context.getSystemService(Context.AUDIO_SERVICE) as AudioManager
    private val soundPool: SoundPool = SoundPool.Builder()
        .setMaxStreams(4)
        .setAudioAttributes(
            AudioAttributes.Builder()
                .setUsage(AudioAttributes.USAGE_GAME)
                .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
                .build()
        )
        .build()

    private val tapId = soundPool.load(context, R.raw.tap, 1)
    private val purrId = soundPool.load(context, R.raw.purr, 1)
    private val fallId = soundPool.load(context, R.raw.fall, 1)
    private val rollId = soundPool.load(context, R.raw.roll, 1)
    private val voiceCatId = soundPool.load(context, R.raw.cute_cat, 1)
    private val voiceDogId = soundPool.load(context, R.raw.cute_dog, 1)
    private val voiceFoxId = soundPool.load(context, R.raw.voice_fox, 1)
    private val voiceBearId = soundPool.load(context, R.raw.voice_bear, 1)
    private val voiceBunnyId = soundPool.load(context, R.raw.voice_bunny, 1)

    /**
     * Converts linear UI slider volume (0..1) into a gentle perceptual amplitude curve
     * so low percentages (e.g. 2%-20%) are genuinely quiet instead of sounding loud.
     */
    private fun perceptualGain(volume: Float): Float {
        val v = volume.coerceIn(0f, 1f)
        if (v <= 0.005f) return 0f
        return v.pow(2.4f) * 0.45f
    }

    fun playCue(cue: Int, animal: String, enabled: Boolean, volume: Float = 0.65f) {
        val baseGain = perceptualGain(volume)
        if (!enabled || baseGain <= 0f || cue == NativePetBridge.SOUND_NONE) return
        if (!shouldPlayNow()) return

        val (sampleId, gain) = when (cue) {
            NativePetBridge.SOUND_TAP -> tapId to baseGain
            NativePetBridge.SOUND_PURR -> purrId to (baseGain * 0.65f)
            NativePetBridge.SOUND_FALL -> fallId to baseGain
            NativePetBridge.SOUND_ROLL -> rollId to baseGain
            NativePetBridge.SOUND_MEOW -> voiceSampleFor(animal) to baseGain
            else -> return
        }
        soundPool.play(sampleId, gain, gain, 1, 0, 1.0f)
    }

    fun playPreview(animal: String, volume: Float) {
        val gain = perceptualGain(volume)
        if (gain <= 0f) return
        if (audioManager.mode != AudioManager.MODE_NORMAL) return
        soundPool.play(voiceSampleFor(animal), gain, gain, 1, 0, 1.0f)
    }

    private fun voiceSampleFor(animal: String): Int = when (animal) {
        "dog" -> voiceDogId
        "fox" -> voiceFoxId
        "bear" -> voiceBearId
        "bunny" -> voiceBunnyId
        else -> voiceCatId
    }

    private fun shouldPlayNow(): Boolean {
        // Respect Silent/Vibrate mode
        if (audioManager.ringerMode != AudioManager.RINGER_MODE_NORMAL) return false
        // Never interrupt phone calls or VoIP
        if (audioManager.mode != AudioManager.MODE_NORMAL) return false
        // Stay quiet when user is watching videos or listening to music
        if (audioManager.isMusicActive) return false
        return true
    }

    fun release() {
        soundPool.release()
    }
}
