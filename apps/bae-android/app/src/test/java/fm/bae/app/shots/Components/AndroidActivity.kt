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
import uniffi.bae_bridge_shared.BridgeQueueWait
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
                                        wait = BridgeQueueWait.PAUSED,
                                        paused = true,
                                    ),
                            ),
                    )
                }
            ActivityContent(
                activity = paused,
                pins = 0.3,
                words = ActivityWords(failure = null, fullDisk = null, uploadsWait = null, pinsWait = "Paused"),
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
                words =
                    ActivityWords(
                        failure = DisplayError("Sync cannot send a change."),
                        fullDisk = null,
                        uploadsWait = null,
                        pinsWait = null,
                    ),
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
    words: ActivityWords = ActivityWords(failure = null, fullDisk = null, uploadsWait = null, pinsWait = null),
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
        lines = activity?.lines ?: TransferLines(syncing = false, uploads = null, pins = null),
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

/** The problem a screen reported, which the preview's row draws as a quiet danger notice with its dismiss button. */
internal val screenProblem =
    AppProblem(
        id = ActivityProblemId.SIGN_IN_SETTINGS,
        title = "Could not pin Glass Harbor",
        advice = null,
        error = DisplayError("Could not pin Glass Harbor"),
    )
