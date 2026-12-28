package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import fm.bae.app.DisplayError
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.activity.AndroidActivityButton
import fm.bae.fastvalues.LatestStream
import org.junit.Test
import uniffi.bae_bridge.BridgeActivityLine

/** The component shots of `AndroidActivityButton`, one for each row of its preview. */
class AndroidActivityButtonShots : BaeBoardShot() {
    @Test
    fun androidComponentActivityButtonMoving() =
        component("android.component.activity-button.moving") { ActivityButton(PreviewData.syncActivity(needsAttention = false)) }

    @Test
    fun androidComponentActivityButtonAttention() =
        component("android.component.activity-button.attention") {
            ActivityButton(idleActivity.withFailure(PreviewData.syncActivity(true).indicator.failure))
        }

    @Test
    fun androidComponentActivityButtonPaused() =
        component("android.component.activity-button.paused") {
            ActivityButton(idleActivity.withHeld())
        }
}

/**
 * The Activity button over [activity], as the library's header holds it, after a status read failed with [error], with
 * the share [uploaded] of the Uploading line's batch done.
 */
@Composable
internal fun ActivityButton(
    activity: PreviewActivity,
    app: List<AppProblem> = emptyList(),
    error: DisplayError? = null,
    uploaded: Double = 0.49,
) {
    val store =
        remember {
            SyncActivityStore(LatestStream.activityBars(mapOf(BridgeActivityLine.UPLOADS to uploaded))).also {
                it.applyIndicator(activity.indicator)
                it.applySyncing(activity.lines.syncing)
                it.applyUploads(activity.lines.uploads)
                it.applyPins(activity.lines.pins)
                it.applyMetadata(activity.lines.metadata)
                if (error != null) it.fail(SyncActivityStore.Read.INDICATOR, error)
            }
        }
    AndroidActivityButton(
        store = store,
        app = app,
        dismissed = emptySet(),
        onDismissProblem = {},
        onOpenSettings = {},
        onOpenDownloads = {},
        onSetDownloadsPaused = {},
    )
}
