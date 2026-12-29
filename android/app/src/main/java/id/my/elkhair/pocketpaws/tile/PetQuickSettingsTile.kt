package id.my.elkhair.pocketpaws.tile

import android.provider.Settings
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService
import id.my.elkhair.pocketpaws.data.PetPreferences
import id.my.elkhair.pocketpaws.overlay.PetOverlayService
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

class PetQuickSettingsTile : TileService() {

    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)

    override fun onStartListening() {
        super.onStartListening()
        refreshTileState()
    }

    override fun onClick() {
        super.onClick()
        if (!Settings.canDrawOverlays(this)) {
            refreshTileState()
            return
        }
        if (PetOverlayService.isRunning.value) {
            PetOverlayService.toggleHide(this)
        } else {
            PetOverlayService.start(this)
        }
        refreshTileState()
    }

    private fun refreshTileState() {
        val tile = qsTile ?: return
        scope.launch {
            val prefs = PetPreferences(this@PetQuickSettingsTile).settingsFlow.first()
            val running = PetOverlayService.isRunning.value
            tile.state = when {
                !Settings.canDrawOverlays(this@PetQuickSettingsTile) -> Tile.STATE_UNAVAILABLE
                running && !prefs.petHidden -> Tile.STATE_ACTIVE
                else -> Tile.STATE_INACTIVE
            }
            tile.updateTile()
        }
    }

    override fun onDestroy() {
        scope.cancel()
        super.onDestroy()
    }
}
