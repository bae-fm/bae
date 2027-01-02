package fm.bae.app.ui.settings

import android.content.Context
import android.text.format.DateUtils
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.SyncLine
import fm.bae.app.ui.components.StatusTone
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone
import java.time.Instant

/** The state in the person's language: core's words for it. */
fun syncStatusText(
    context: Context,
    shown: BridgeSyncShown,
): String = context.coreString(shown.status)

/** When sync last finished, as "2 hours ago". */
fun syncLastSyncedText(
    moment: Instant,
    now: Instant,
): CharSequence {
    val then = moment.toEpochMilli()
    return DateUtils.getRelativeTimeSpanString(then, now.toEpochMilli(), DateUtils.MINUTE_IN_MILLIS)
}

/** The color a state reads in; none for the ordinary states. */
fun BridgeSyncTone.statusTone(): StatusTone? =
    when (this) {
        BridgeSyncTone.NEUTRAL -> null
        BridgeSyncTone.SUCCESS -> StatusTone.SUCCESS
        BridgeSyncTone.WARNING -> StatusTone.WARNING
        BridgeSyncTone.DANGER -> StatusTone.DANGER
    }

/**
 * The words for the sync state a line holds: core's for a state as read, this app's for a read that failed; none
 * before the first read.
 */
fun syncLineText(
    context: Context,
    line: SyncLine,
): String? =
    when (line) {
        SyncLine.Checking -> null
        SyncLine.Unreadable -> context.getString(R.string.settings_sync_unreadable)
        is SyncLine.Read -> syncStatusText(context, line.shown)
    }

/** Which provider a location is on. */
internal fun storageProvider(location: BridgeStorageLocation): BridgeCloudProvider =
    when (location) {
        is BridgeStorageLocation.S3 -> BridgeCloudProvider.S3
        is BridgeStorageLocation.Dropbox -> BridgeCloudProvider.DROPBOX
        is BridgeStorageLocation.OneDrive -> BridgeCloudProvider.ONE_DRIVE
        is BridgeStorageLocation.CloudKit -> BridgeCloudProvider.CLOUD_KIT
        is BridgeStorageLocation.OwnComputer -> BridgeCloudProvider.OWN_COMPUTER
        is BridgeStorageLocation.StorageService -> BridgeCloudProvider.STORAGE_SERVICE
    }
