package fm.bae.app.ui.playback

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.LocalBugReports
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.openTestLibrary
import fm.bae.app.playback.queueStatus
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** What the queue sheet shows before the app has read core's queue status. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidPlaybackQueueStatusTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theQueueSaysItIsEmptyOnlyOnceItsStatusSaysSo() {
        val session = openTestLibrary(FakeAppHandle())
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(LocalBugReports provides session.bugs) {
                    AndroidPlaybackQueue(session = session, onDismiss = {})
                }
            }
        }
        compose.onNodeWithText("Queue is empty").assertDoesNotExist()

        compose.runOnUiThread { session.playback.onQueueStatus(queueStatus()) }

        compose.onNodeWithText("Queue is empty").assertIsDisplayed()
    }
}
