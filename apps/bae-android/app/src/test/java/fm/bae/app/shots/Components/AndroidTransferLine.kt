package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.activity.AndroidTransferLine
import fm.bae.app.ui.activity.PausePinning
import fm.bae.app.ui.activity.TransferShare
import fm.bae.fastvalues.LatestStream
import org.junit.Test
import uniffi.bae_bridge.BridgeActivityLine

/** The component shots of `AndroidTransferLine`, one for each row of its preview. */
class AndroidTransferLineShots : BaeBoardShot() {
    @Test
    fun androidComponentTransferLineSyncing() =
        component("android.component.transfer-line.syncing") {
            val store = remember { SyncActivityStore(LatestStream.activityBars(emptyMap())) }
            AndroidTransferLine(
                title = "Syncing changes",
                count = null,
                share = TransferShare.FollowedOrMoving(store.bar(BridgeActivityLine.SYNCING_CHANGES)),
            )
        }

    @Test
    fun androidComponentTransferLineSyncingCounted() =
        component("android.component.transfer-line.syncing-counted") {
            Line("Syncing changes", count = null, BridgeActivityLine.SYNCING_CHANGES, SYNC_SHARE)
        }

    @Test
    fun androidComponentTransferLineUploading() =
        component("android.component.transfer-line.uploading") {
            Line("Uploading", "1 of 2 releases", BridgeActivityLine.UPLOADS, BAR_SHARE)
        }

    @Test
    fun androidComponentTransferLinePinning() =
        component("android.component.transfer-line.pinning") {
            Line("Pinning", "1 of 3 releases", BridgeActivityLine.PINS, PIN_SHARE, paused = false)
        }

    @Test
    fun androidComponentTransferLineWaiting() =
        component("android.component.transfer-line.waiting") {
            Line("Pinning", "Waiting for network", BridgeActivityLine.PINS, PIN_SHARE, paused = false)
        }

    @Test
    fun androidComponentTransferLinePaused() =
        component("android.component.transfer-line.paused") {
            Line("Pinning", "Paused", BridgeActivityLine.PINS, PIN_SHARE, paused = true)
        }
}

private const val BAR_SHARE = 0.43

private const val PIN_SHARE = 0.3

private const val SYNC_SHARE = 0.6

/** A transfer line whose bar holds [share] of [line]; [paused] gives it the Pause or Resume button, null leaves it out. */
@Composable
private fun Line(
    title: String,
    count: String?,
    line: BridgeActivityLine,
    share: Double,
    paused: Boolean? = null,
) {
    val store = remember { SyncActivityStore(LatestStream.activityBars(mapOf(line to share))) }
    AndroidTransferLine(
        title = title,
        count = count,
        share = TransferShare.Followed(store.bar(line)),
        end = paused?.let { { PausePinning(paused = it, onClick = {}) } },
    )
}
