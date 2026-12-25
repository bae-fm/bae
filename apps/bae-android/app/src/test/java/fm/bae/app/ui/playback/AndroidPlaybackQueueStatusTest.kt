package fm.bae.app.ui.playback

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.LocalBugReports
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.openTestLibrary
import fm.bae.app.playback.onQueueValue
import fm.bae.app.playback.playbackValues
import fm.bae.app.playback.playingState
import fm.bae.app.playback.queueSnapshot
import fm.bae.app.playback.queueStatus
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeQueueEntry

/** What the queue sheet shows as core's queue status and playback arrive. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class AndroidPlaybackQueueStatusTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun theQueueSaysItIsEmptyOnlyOnceItsStatusSaysSo() {
        val session = showQueue()
        compose.onNodeWithText("Queue is empty").assertDoesNotExist()

        compose.runOnUiThread { session.playback.onQueueStatus(queueStatus()) }

        compose.onNodeWithText("Queue is empty").assertIsDisplayed()
    }

    @Test
    @Config(qualifiers = "w400dp-h400dp")
    fun atItsTopTheQueueShowsTheTrackThatStartsToPlay() {
        val session = showQueue()
        val entries = (1..20).map { BridgeQueueEntry("entry-$it", BridgeFixtures.browseTrack(id = "track-$it")) }
        compose.runOnUiThread {
            session.playback.onQueueValue(
                queueSnapshot(
                    manual = entries,
                    context = null,
                    shuffled = false,
                    hasNext = true,
                    hasPrevious = false,
                    upNextCount = entries.size.toUInt(),
                    isEmpty = false,
                ),
            )
        }
        compose.onNodeWithText("Up next").assertIsDisplayed()

        compose.runOnUiThread { session.playback.applyValues(playbackValues(playingState(title = "Playing Title"))) }

        compose.onNodeWithText("Now playing").assertIsDisplayed()
        compose.onNodeWithText("Playing Title").assertIsDisplayed()
    }

    private fun showQueue(): OpenLibrary {
        val session = openTestLibrary(FakeAppHandle())
        compose.setContent {
            TestTheme {
                CompositionLocalProvider(
                    LocalBugReports provides session.bugs,
                    LocalImageStore provides ImageStore.unresolved(),
                ) {
                    AndroidPlaybackQueue(session = session, onDismiss = {})
                }
            }
        }
        return session
    }
}
