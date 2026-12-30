package id.my.elkhair.pocketpaws.notif

import android.content.ComponentName
import android.content.Context
import android.provider.Settings
import android.service.notification.NotificationListenerService
import android.service.notification.StatusBarNotification
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.asSharedFlow

/**
 * Optional, 100% local-only NotificationListenerService.
 * NEVER reads, stores, or transmits notification message contents or extras.
 * Only emits an empty ping signal when a new user-facing notification arrives
 * so the pet can perk up and glance toward the status bar.
 */
class PetNotificationListener : NotificationListenerService() {

    companion object {
        private val _notificationPing = MutableSharedFlow<Unit>(extraBufferCapacity = 4)
        val notificationPing: SharedFlow<Unit> = _notificationPing.asSharedFlow()

        fun isAccessGranted(context: Context): Boolean {
            val flat = Settings.Secure.getString(
                context.contentResolver,
                "enabled_notification_listeners"
            ) ?: return false
            val myComponent = ComponentName(context, PetNotificationListener::class.java).flattenToString()
            return flat.split(":").any { it.equals(myComponent, ignoreCase = true) }
        }
    }

    override fun onNotificationPosted(sbn: StatusBarNotification?) {
        if (sbn == null) return
        // Ignore our own overlay notification & ongoing silent system notifications
        if (sbn.packageName == packageName || sbn.packageName.startsWith("id.my.elkhair.petscreen")) return
        if (sbn.isOngoing) return
        _notificationPing.tryEmit(Unit)
    }
}
