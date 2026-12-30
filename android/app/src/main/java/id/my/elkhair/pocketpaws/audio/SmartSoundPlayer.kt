package id.my.elkhair.pocketpaws.audio

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.SoundPool
import android.os.SystemClock
import android.util.Log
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

    @Volatile
    private var lastSelfPlayMs: Long = 0L
    @Volatile
    private var lastStreamId: Int = 0

    private val tapId = soundPool.load(context, R.raw.tap, 1)
    private val purrId = soundPool.load(context, R.raw.purr, 1)
    private val fallId = soundPool.load(context, R.raw.fall, 1)
    private val rollId = soundPool.load(context, R.raw.roll, 1)
    private val dizzyId = soundPool.load(context, R.raw.dizzy, 1)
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

        val (sampleId, gain, interruptPrevious) = when (cue) {
            NativePetBridge.SOUND_TAP -> Triple(tapId, baseGain, false)
            NativePetBridge.SOUND_PURR -> Triple(purrId, baseGain * 0.85f, false)
            NativePetBridge.SOUND_FALL -> Triple(fallId, baseGain, true)
            NativePetBridge.SOUND_ROLL -> Triple(rollId, baseGain, true)
            NativePetBridge.SOUND_DIZZY -> Triple(dizzyId, baseGain, true)
            NativePetBridge.SOUND_MEOW -> Triple(voiceSampleFor(animal), baseGain, true)
            else -> return
        }
        if (interruptPrevious && lastStreamId != 0) {
            soundPool.stop(lastStreamId)
        }
        lastSelfPlayMs = SystemClock.elapsedRealtime()
        lastStreamId = soundPool.play(sampleId, gain, gain, 1, 0, 1.0f)
        Log.i("PetScreenAudio", "playCue cue=$cue animal=$animal gain=$gain stream=$lastStreamId")
    }

    fun playPreview(animal: String, volume: Float) {
        val gain = perceptualGain(volume)
        if (gain <= 0f) return
        if (audioManager.mode != AudioManager.MODE_NORMAL) return
        if (lastStreamId != 0) soundPool.stop(lastStreamId)
        lastSelfPlayMs = SystemClock.elapsedRealtime()
        lastStreamId = soundPool.play(voiceSampleFor(animal), gain, gain, 1, 0, 1.0f)
    }

    private fun voiceSampleFor(animal: String): Int = when (animal) {
        "dog" -> voiceDogId
        "fox" -> voiceFoxId
        "bear" -> voiceBearId
        "bunny" -> voiceBunnyId
        else -> voiceCatId
    }

    private fun shouldPlayNow(): Boolean {
        // Never interrupt phone calls or VoIP
        if (audioManager.mode != AudioManager.MODE_NORMAL) {
            Log.i("PetScreenAudio", "muted: audioMode=${audioManager.mode}")
            return false
        }
        // Respect Media volume (USAGE_GAME uses STREAM_MUSIC; never block just because
        // ringtone/notifications are on Silent/Vibrate on phones or Wi-Fi tablets!)
        if (audioManager.getStreamVolume(AudioManager.STREAM_MUSIC) <= 0) {
            Log.i("PetScreenAudio", "muted: media volume is 0")
            return false
        }
        // Stay quiet when ANOTHER app is playing music/video,
        // but NEVER self-mute because our own SoundPool just played purr/tap!
        val ownSoundRecentlyPlayed = (SystemClock.elapsedRealtime() - lastSelfPlayMs) < 2800L
        if (audioManager.isMusicActive && !ownSoundRecentlyPlayed) {
            Log.i("PetScreenAudio", "muted: external media active")
            return false
        }
        return true
    }

    fun release() {
        soundPool.release()
    }
}
