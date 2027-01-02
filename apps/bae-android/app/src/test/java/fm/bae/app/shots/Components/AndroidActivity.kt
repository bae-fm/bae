package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import fm.bae.app.DisplayError
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.ActivityProblemId
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.activity.ActivityWords
import fm.bae.app.ui.activity.AndroidActivity
import fm.bae.app.ui.activity.TransferLines
import fm.bae.app.ui.activity.activityProblems
import fm.bae.fastvalues.LatestStream
import org.junit.Test
import uniffi.bae_bridge.BridgeActivityLine
import uniffi.bae_bridge_shared.BridgeMetadataWait
import uniffi.bae_bridge_shared.BridgeQueueWait
import uniffi.bae_bridge_shared.BridgeTransferWait
import uniffi.bae_bridge_sync.BridgeDownloadQueueActivity
import uniffi.bae_bridge_sync.BridgeTransferBatch

/** The component shots of `AndroidActivity`, one for each row of its preview. */
class AndroidActivityShots : BaeBoardShot() {
    @Test
    fun androidComponentActivityUpToDate() = component("android.component.activity.up-to-date") { ActivityContent(activity = idleActivity) }

    @Test
    fun androidComponentActivityTransfers() =
        component("android.component.activity.transfers") {
            ActivityContent(activity = PreviewData.syncActivity(needsAttention = false), uploads = 0.43, pins = 0.3)
        }

    @Test
    fun androidComponentActivityPinningPaused() =
        component("android.component.activity.pinning-paused") {
            val paused =
                idleActivity.withHeld().let {
                    it.copy(
                        lines =
                            it.lines.copy(
                                pins =
                                    BridgeDownloadQueueActivity(
                                        BridgeTransferBatch(done = 1u, total = 3u),
                                        wait = BridgeQueueWait.Transfer(BridgeTransferWait.Paused),
                                        paused = true,
                                    ),
                            ),
                    )
                }
            ActivityContent(
                activity = paused,
                pins = 0.3,
                words = noWords.copy(pinsWait = "Paused"),
            )
        }

    @Test
    fun androidComponentActivityMetadata() =
        component("android.component.activity.metadata") { ActivityContent(activity = idleActivity.withMetadata()) }

    @Test
    fun androidComponentActivityMetadataWaits() =
        component("android.component.activity.metadata-waits") {
            ActivityContent(
                activity = idleActivity.withMetadata(wait = BridgeMetadataWait.MusicBrainzBusy),
                words = noWords.copy(metadataWait = "MusicBrainz is busy"),
            )
        }

    @Test
    fun androidComponentActivityStatusUnknown() =
        component("android.component.activity.status-unknown") {
            ActivityContent(activity = null, error = DisplayError("bae couldn’t read the sync status."))
        }

    @Test
    fun androidComponentActivitySyncNeedsYou() =
        component("android.component.activity.sync-needs-you") {
            ActivityContent(
                activity = PreviewData.syncActivity(needsAttention = true),
                words = noWords.copy(failure = DisplayError("Sync cannot send a change.")),
            )
        }

    @Test
    fun androidComponentActivityAScreenSProblem() =
        component("android.component.activity.a-screen-s-problem") {
            ActivityContent(activity = idleActivity, app = listOf(screenProblem))
        }
}

@Composable
internal fun ActivityContent(
    activity: PreviewActivity?,
    uploads: Double = 0.0,
    pins: Double = 0.0,
    words: ActivityWords = noWords,
    error: DisplayError? = null,
    app: List<AppProblem> = emptyList(),
) {
    val store =
        remember {
            SyncActivityStore(
                LatestStream.activityBars(
                    mapOf(
                        BridgeActivityLine.UPLOADS to uploads,
                        BridgeActivityLine.PINS to pins,
                    ),
                ),
            )
        }
    AndroidActivity(
        problems = activityProblems(app, activity?.indicator, error, emptySet()),
        app = app,
        lines = activity?.lines ?: TransferLines(syncing = false, syncingBarFailed = false, uploads = null, pins = null, metadata = null),
        words = words,
        error = error,
        bar = store::bar,
        onDismissProblem = {},
        onOpenDetails = {},
        onOpenSettings = {},
        onOpenDownloads = {},
        onSetDownloadsPaused = {},
    )
}

/** The words of an activity with nothing failing and nothing waiting. */
internal val noWords = ActivityWords(failure = null, fullDisk = null, uploadsWait = null, pinsWait = null, metadataWait = null)

/** The problem a screen reported, which the preview's row draws as a quiet danger notice with its dismiss button. */
internal val screenProblem =
    AppProblem(
        id = ActivityProblemId.SIGN_IN_SETTINGS,
        title = "Could not pin Glass Harbor",
        advice = null,
        error = DisplayError("Could not pin Glass Harbor"),
    )
