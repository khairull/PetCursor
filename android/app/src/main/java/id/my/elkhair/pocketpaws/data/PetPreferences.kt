package id.my.elkhair.pocketpaws.data

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.floatPreferencesKey
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import androidx.datastore.preferences.preferencesDataStore
import id.my.elkhair.pocketpaws.engine.NativePetBridge
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.map

private val Context.dataStore by preferencesDataStore(name = "pocket_paws_prefs")

data class PetSettings(
    val styleId: String = "tuxedo",
    val customStyleJson: String = "",
    val petSize: Float = 1.0f,
    val petOpacity: Float = 1.0f,
    val keyboardMode: Int = NativePetBridge.KEYBOARD_MODE_SIT,
    val autoRoaming: Boolean = false,
    val smartSounds: Boolean = true,
    val soundVolume: Float = 0.65f,
    val batteryReactions: Boolean = true,
    val petHidden: Boolean = false,
    val toy: String = "yarn",
    val power: String = "none",
    val powerColor: String = "auto",
    val shakeReaction: Boolean = true,
    val fullscreenAutoHide: Boolean = true,
    val notifReaction: Boolean = false,
    val studioTheme: String = "peach"
)

class PetPreferences(private val context: Context) {
    private object Keys {
        val STYLE_ID = stringPreferencesKey("style_id")
        val CUSTOM_STYLE_JSON = stringPreferencesKey("custom_style_json")
        val PET_SIZE = floatPreferencesKey("pet_size")
        val PET_OPACITY = floatPreferencesKey("pet_opacity")
        val KEYBOARD_MODE = intPreferencesKey("keyboard_mode")
        val AUTO_ROAMING = booleanPreferencesKey("auto_roaming")
        val SMART_SOUNDS = booleanPreferencesKey("smart_sounds")
        val SOUND_VOLUME = floatPreferencesKey("sound_volume")
        val BATTERY_REACTIONS = booleanPreferencesKey("battery_reactions")
        val PET_HIDDEN = booleanPreferencesKey("pet_hidden")
        val TOY = stringPreferencesKey("toy")
        val POWER = stringPreferencesKey("power")
        val POWER_COLOR = stringPreferencesKey("power_color")
        val SHAKE_REACTION = booleanPreferencesKey("shake_reaction")
        val FULLSCREEN_AUTO_HIDE = booleanPreferencesKey("fullscreen_auto_hide")
        val NOTIF_REACTION = booleanPreferencesKey("notif_reaction")
        val STUDIO_THEME = stringPreferencesKey("studio_theme")
    }

    val settingsFlow: Flow<PetSettings> = context.dataStore.data.map { prefs ->
        PetSettings(
            styleId = prefs[Keys.STYLE_ID] ?: "tuxedo",
            customStyleJson = prefs[Keys.CUSTOM_STYLE_JSON] ?: "",
            petSize = prefs[Keys.PET_SIZE] ?: 1.0f,
            petOpacity = (prefs[Keys.PET_OPACITY] ?: 1.0f).coerceIn(0.5f, 1.0f),
            keyboardMode = prefs[Keys.KEYBOARD_MODE] ?: NativePetBridge.KEYBOARD_MODE_SIT,
            autoRoaming = prefs[Keys.AUTO_ROAMING] ?: false,
            smartSounds = prefs[Keys.SMART_SOUNDS] ?: true,
            soundVolume = (prefs[Keys.SOUND_VOLUME] ?: 0.65f).coerceIn(0f, 1f),
            batteryReactions = prefs[Keys.BATTERY_REACTIONS] ?: true,
            petHidden = prefs[Keys.PET_HIDDEN] ?: false,
            toy = prefs[Keys.TOY] ?: "yarn",
            power = prefs[Keys.POWER] ?: "none",
            powerColor = prefs[Keys.POWER_COLOR] ?: "auto",
            shakeReaction = prefs[Keys.SHAKE_REACTION] ?: true,
            fullscreenAutoHide = prefs[Keys.FULLSCREEN_AUTO_HIDE] ?: true,
            notifReaction = prefs[Keys.NOTIF_REACTION] ?: false,
            studioTheme = prefs[Keys.STUDIO_THEME] ?: "peach"
        )
    }

    suspend fun selectPreset(id: String, customStyleJson: String = "") {
        context.dataStore.edit {
            it[Keys.STYLE_ID] = id
            it[Keys.CUSTOM_STYLE_JSON] = customStyleJson
        }
    }

    suspend fun setCustomStyleJson(json: String) {
        context.dataStore.edit { it[Keys.CUSTOM_STYLE_JSON] = json }
    }

    suspend fun setPetSize(size: Float) {
        context.dataStore.edit { it[Keys.PET_SIZE] = size.coerceIn(0.55f, 1.8f) }
    }

    suspend fun setPetOpacity(opacity: Float) {
        context.dataStore.edit { it[Keys.PET_OPACITY] = opacity.coerceIn(0.5f, 1.0f) }
    }

    suspend fun setKeyboardMode(mode: Int) {
        context.dataStore.edit { it[Keys.KEYBOARD_MODE] = mode }
    }

    suspend fun setAutoRoaming(enabled: Boolean) {
        context.dataStore.edit { it[Keys.AUTO_ROAMING] = enabled }
    }

    suspend fun setSmartSounds(enabled: Boolean) {
        context.dataStore.edit { it[Keys.SMART_SOUNDS] = enabled }
    }

    suspend fun setSoundVolume(volume: Float) {
        context.dataStore.edit { it[Keys.SOUND_VOLUME] = volume.coerceIn(0f, 1f) }
    }

    suspend fun setBatteryReactions(enabled: Boolean) {
        context.dataStore.edit { it[Keys.BATTERY_REACTIONS] = enabled }
    }

    suspend fun setPetHidden(hidden: Boolean) {
        context.dataStore.edit { it[Keys.PET_HIDDEN] = hidden }
    }

    suspend fun setToy(toy: String) {
        context.dataStore.edit { it[Keys.TOY] = toy }
    }

    suspend fun setPower(power: String) {
        context.dataStore.edit { it[Keys.POWER] = power }
    }

    suspend fun setPowerColor(hex: String) {
        context.dataStore.edit { it[Keys.POWER_COLOR] = hex }
    }

    suspend fun setShakeReaction(enabled: Boolean) {
        context.dataStore.edit { it[Keys.SHAKE_REACTION] = enabled }
    }

    suspend fun setFullscreenAutoHide(enabled: Boolean) {
        context.dataStore.edit { it[Keys.FULLSCREEN_AUTO_HIDE] = enabled }
    }

    suspend fun setNotifReaction(enabled: Boolean) {
        context.dataStore.edit { it[Keys.NOTIF_REACTION] = enabled }
    }

    suspend fun setStudioTheme(themeId: String) {
        context.dataStore.edit { it[Keys.STUDIO_THEME] = themeId }
    }
}
