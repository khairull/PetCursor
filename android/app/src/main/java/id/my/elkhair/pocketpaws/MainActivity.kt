package id.my.elkhair.pocketpaws

import android.Manifest
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.core.content.ContextCompat
import androidx.lifecycle.lifecycleScope
import id.my.elkhair.pocketpaws.audio.SmartSoundPlayer
import id.my.elkhair.pocketpaws.data.PetPreferences
import id.my.elkhair.pocketpaws.data.PetSettings
import id.my.elkhair.pocketpaws.notif.PetNotificationListener
import id.my.elkhair.pocketpaws.overlay.PetOverlayService
import id.my.elkhair.pocketpaws.ui.StudioScreen
import id.my.elkhair.pocketpaws.ui.theme.PocketPawsTheme
import kotlinx.coroutines.launch

class MainActivity : ComponentActivity() {

    private lateinit var prefs: PetPreferences
    private lateinit var previewSoundPlayer: SmartSoundPlayer
    private var hasOverlayPermission by mutableStateOf(false)
    private var hasNotifAccess by mutableStateOf(false)

    private val notifPermissionLauncher = registerForActivityResult(
        ActivityResultContracts.RequestPermission()
    ) {
        if (Settings.canDrawOverlays(this)) {
            PetOverlayService.start(this)
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        prefs = PetPreferences(this)
        previewSoundPlayer = SmartSoundPlayer(this)
        hasOverlayPermission = Settings.canDrawOverlays(this)
        hasNotifAccess = PetNotificationListener.isAccessGranted(this)

        setContent {
            val settings by prefs.settingsFlow.collectAsState(initial = PetSettings())
            val isRunning by PetOverlayService.isRunning.collectAsState()

            PocketPawsTheme(themeId = settings.studioTheme) {
                StudioScreen(
                    settings = settings,
                    hasOverlayPermission = hasOverlayPermission,
                    hasNotifAccess = hasNotifAccess,
                    isServiceRunning = isRunning,
                    onRequestOverlayPermission = { openOverlaySettings() },
                    onOpenNotifAccessSettings = { openNotifAccessSettings() },
                    onStartService = { startPetWithNotifCheck() },
                    onStopService = { PetOverlayService.stop(this) },
                    onToggleHide = { PetOverlayService.toggleHide(this) },
                    onLaunchLaserPlay = {
                        PetOverlayService.toggleLaser(this)
                        moveTaskToBack(true)
                    },
                    onSelectPreset = { id, customJson ->
                        lifecycleScope.launch { prefs.selectPreset(id, customJson) }
                    },
                    onUpdateCustomStyle = { json -> lifecycleScope.launch { prefs.setCustomStyleJson(json) } },
                    onSelectToy = { toy -> lifecycleScope.launch { prefs.setToy(toy) } },
                    onSelectPower = { power -> lifecycleScope.launch { prefs.setPower(power) } },
                    onSelectPowerColor = { hex -> lifecycleScope.launch { prefs.setPowerColor(hex) } },
                    onChangeKeyboardMode = { mode -> lifecycleScope.launch { prefs.setKeyboardMode(mode) } },
                    onToggleAutoRoaming = { on -> lifecycleScope.launch { prefs.setAutoRoaming(on) } },
                    onChangePetSize = { size -> lifecycleScope.launch { prefs.setPetSize(size) } },
                    onChangePetOpacity = { opacity -> lifecycleScope.launch { prefs.setPetOpacity(opacity) } },
                    onToggleSmartSounds = { on -> lifecycleScope.launch { prefs.setSmartSounds(on) } },
                    onChangeSoundVolume = { vol -> lifecycleScope.launch { prefs.setSoundVolume(vol) } },
                    onPreviewSoundVolume = { animal, vol -> previewSoundPlayer.playPreview(animal, vol) },
                    onPreviewSoundCue = { cue, animal ->
                        previewSoundPlayer.playCue(cue, animal, settings.smartSounds, settings.soundVolume)
                    },
                    onToggleBatteryReactions = { on -> lifecycleScope.launch { prefs.setBatteryReactions(on) } },
                    onToggleShakeReaction = { on -> lifecycleScope.launch { prefs.setShakeReaction(on) } },
                    onToggleFullscreenAutoHide = { on -> lifecycleScope.launch { prefs.setFullscreenAutoHide(on) } },
                    onToggleNotifReaction = { on -> lifecycleScope.launch { prefs.setNotifReaction(on) } },
                    onSelectStudioTheme = { themeId -> lifecycleScope.launch { prefs.setStudioTheme(themeId) } },
                    onOpenPrivacyPolicy = { openPrivacyPolicy() }
                )
            }
        }
    }

    override fun onResume() {
        super.onResume()
        hasOverlayPermission = Settings.canDrawOverlays(this)
        val granted = PetNotificationListener.isAccessGranted(this)
        if (granted && !hasNotifAccess) {
            lifecycleScope.launch { prefs.setNotifReaction(true) }
        }
        hasNotifAccess = granted
    }

    override fun onDestroy() {
        if (::previewSoundPlayer.isInitialized) {
            previewSoundPlayer.release()
        }
        super.onDestroy()
    }

    private fun openOverlaySettings() {
        val intent = Intent(
            Settings.ACTION_MANAGE_OVERLAY_PERMISSION,
            Uri.parse("package:$packageName")
        )
        startActivity(intent)
    }

    private fun openNotifAccessSettings() {
        val intent = Intent(Settings.ACTION_NOTIFICATION_LISTENER_SETTINGS)
        startActivity(intent)
    }

    private fun openPrivacyPolicy() {
        val intent = Intent(
            Intent.ACTION_VIEW,
            Uri.parse("https://elkhair.my.id/kebijakan-privasi/#petscreen")
        )
        runCatching { startActivity(intent) }
    }

    private fun startPetWithNotifCheck() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU &&
            ContextCompat.checkSelfPermission(this, Manifest.permission.POST_NOTIFICATIONS) !=
            PackageManager.PERMISSION_GRANTED
        ) {
            notifPermissionLauncher.launch(Manifest.permission.POST_NOTIFICATIONS)
        } else {
            PetOverlayService.start(this)
        }
    }
}
