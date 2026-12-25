package fm.bae.app.ui.settings

import android.content.Context
import android.text.format.DateUtils
import androidx.annotation.StringRes
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.SyncLine
import fm.bae.app.ui.components.StatusTone
import uniffi.bae_bridge_shared.BridgeCloudProvider
import uniffi.bae_bridge_shared.BridgeStorageLocation
import uniffi.bae_bridge_shared.BridgeSyncCause
import uniffi.bae_bridge_shared.BridgeSyncRemoval
import uniffi.bae_bridge_shared.BridgeSyncShown
import uniffi.bae_bridge_shared.BridgeSyncTone

/** The state in the person's language: core's words for it. */
fun syncStatusText(
    context: Context,
    shown: BridgeSyncShown,
): String = context.coreString(shown.statusKey)

/** Why the state is what it is, in core's words but for the causes that name the device, which this app words. */
internal fun syncCauseText(
    context: Context,
    cause: BridgeSyncCause,
): String =
    when (cause) {
        is BridgeSyncCause.Message -> {
            context.coreString(cause.message)
        }

        BridgeSyncCause.AwaitingFreshCopy -> {
            context.getString(R.string.sync_cause_fresh_copy)
        }

        is BridgeSyncCause.Offline -> {
            context.getString(offlineCauseString(cause.unsentChanges))
        }

        is BridgeSyncCause.NoAccess -> {
            noAccessCauseText(context, cause.provider)
        }

        BridgeSyncCause.ClockWrong -> {
            context.getString(R.string.sync_cause_clock_wrong)
        }

        is BridgeSyncCause.Removed -> {
            context.getString(removedCauseString(cause.removal))
        }

        BridgeSyncCause.DeviceDiskFull -> {
            context.getString(R.string.sync_cause_disk_full)
        }

        BridgeSyncCause.DeviceReplaced -> {
            context.getString(R.string.sync_cause_device_replaced)
        }

        BridgeSyncCause.DeviceKeysUnreadable -> {
            context.getString(R.string.sync_cause_keys_unreadable)
        }

        BridgeSyncCause.BaeProblemOnDevice -> {
            context.getString(R.string.sync_cause_bae_problem)
        }

        is BridgeSyncCause.EnterNewRestoreCode -> {
            listOfNotNull(
                cause.madeOn?.let(context::coreString),
                context.getString(R.string.sync_cause_enter_new_restore_code),
            ).joinToString(" ")
        }

        is BridgeSyncCause.SignedOut -> {
            signedOutCauseText(context, cause.provider)
        }

        // Android offers no iCloud; its line is iCloud's sign-out.
        BridgeSyncCause.ICloudAccountRefused -> {
            signedOutCauseText(context, BridgeCloudProvider.CLOUD_KIT)
        }
    }

/** When an offline device syncs again, and what waits on it until then. */
@StringRes
private fun offlineCauseString(unsentChanges: Boolean): Int =
    if (unsentChanges) R.string.sync_cause_offline_unsent else R.string.sync_cause_offline

/** Who was removed from the library, and how this device reconnects. */
@StringRes
private fun removedCauseString(removal: BridgeSyncRemoval): Int =
    when (removal) {
        BridgeSyncRemoval.DEVICE -> R.string.sync_cause_removed_device
        BridgeSyncRemoval.MEMBER -> R.string.sync_cause_removed_member
    }

/** Why this device can't reach the library, and whom to ask. An S3 library names its storage and no provider. */
private fun noAccessCauseText(
    context: Context,
    provider: BridgeCloudProvider,
): String =
    when (provider) {
        BridgeCloudProvider.S3 -> {
            context.getString(R.string.sync_cause_no_access_s3)
        }

        BridgeCloudProvider.DROPBOX, BridgeCloudProvider.ONE_DRIVE, BridgeCloudProvider.CLOUD_KIT -> {
            context.getString(R.string.sync_cause_no_access, context.getString(cloudProviderName(provider)))
        }
    }

/**
 * What happens to this device's changes while it is signed out of [provider]. An S3 library has no sign-in, so its line
 * names none.
 */
private fun signedOutCauseText(
    context: Context,
    provider: BridgeCloudProvider,
): String =
    when (provider) {
        BridgeCloudProvider.S3 -> {
            context.getString(R.string.sync_cause_changes_stay)
        }

        BridgeCloudProvider.DROPBOX, BridgeCloudProvider.ONE_DRIVE, BridgeCloudProvider.CLOUD_KIT -> {
            context.getString(R.string.sync_cause_sign_in_again, context.getString(cloudProviderName(provider)))
        }
    }

/** When sync last finished, as "2 hours ago". */
fun syncLastSyncedText(
    moment: java.time.Instant,
    now: java.time.Instant,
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
    }
