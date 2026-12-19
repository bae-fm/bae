package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.ui.AppProblem
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.sync.AndroidActivityButton
import org.junit.Test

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

/** The Activity button over [activity], as the library's header holds it. */
@Composable
internal fun ActivityButton(
    activity: PreviewActivity,
    app: List<AppProblem> = emptyList(),
) {
    val store =
        remember {
            SyncActivityStore().also {
                it.applyIndicator(activity.indicator)
                it.applySyncing(activity.lines.syncing)
                it.applyUploads(activity.lines.uploads)
                it.applyPins(activity.lines.pins)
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
