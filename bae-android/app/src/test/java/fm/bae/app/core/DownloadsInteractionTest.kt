package fm.bae.app.core

import android.os.Looper
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.activity.MainActivity
import fm.bae.app.data.ListPageState
import fm.bae.app.data.LiveValue
import fm.bae.app.finishOnMain
import fm.bae.app.session.AppSessionHolder
import fm.bae.app.session.BaeApp
import fm.bae.app.ui.work.Interaction
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.cancel
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/** Each interaction with the Pinning screen and its rows, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class DownloadsInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    /**
     * Pauses pinning, so a queued pin stays in the queue, then pins the run's album from its page and goes back to
     * the library, whose Activity button then shows the queue.
     */
    private fun queueAPausedPin() {
        compose.startOnTheLibrary()
        val handle = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }.appHandle
        val scope = MainScope()
        finishOnMain(scope, "pausing pinning") { handle.transfersArea.setDownloadsPaused(true) }
        scope.cancel()
        compose.clickText(TWELVE_DISC_ALBUM)
        compose.onNodeWithContentDescription("Album options").performClick()
        compose.waitForIdle()
        compose.clickText("Pin")
        compose.onNodeWithContentDescription("Back to library").performClick()
        compose.waitForIdle()
    }

    private fun openPinning() {
        queueAPausedPin()
        compose.onNodeWithContentDescription("Activity").performClick()
        compose.waitForIdle()
        compose.clickText("Pinning")
        compose.waitForText("Queued to pin")
    }

    @Test
    fun thePinningLineOpensTheQueue() {
        queueAPausedPin()
        compose.onNodeWithContentDescription("Activity").performClick()
        compose.waitForIdle()

        val counter =
            compose.counting {
                compose.clickText("Pinning")
                compose.waitForText("Queued to pin")
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertIsDisplayed()
        compose.onNodeWithText("Resume").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_PINNING, counter)
    }

    @Test
    fun resumePinsTheQueuedRelease() {
        openPinning()

        val counter =
            compose.counting {
                compose.clickText("Resume")
                compose.waitForText("Nothing to pin")
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        assertWithinBudget(Interaction.RESUME_PINNING, counter)
    }

    @Test
    fun cancelTakesThePinOutOfTheQueue() {
        openPinning()
        val session = checkNotNull(AppSessionHolder.currentSession()) { "the app has opened no library" }
        val reads = checkNotNull((compose.activity.application as BaeApp).coreWaits).reads

        // Core sends the queue's counts and the rows' count in either order. The clock stands still until both have
        // arrived and been handed on, so one frame shows both and the screen's work does not depend on which came first.
        val counter =
            compose.counting {
                compose.mainClock.autoAdvance = false
                compose.onNodeWithContentDescription("Cancel").performClick()
                compose.waitUntil(HANG_GUARD_MS) {
                    reads.releaseAnswer()
                    shadowOf(Looper.getMainLooper()).idle()
                    (session.downloadStore.state.value as? LiveValue.Current)?.value?.hasEntries == false &&
                        session.browserPages.downloads.state == ListPageState.Counted(0)
                }
                compose.mainClock.autoAdvance = true
                compose.waitForText("Nothing to pin")
            }

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        assertWithinBudget(Interaction.CANCEL_PIN, counter)
    }

    @Test
    fun pinsAtOnceSelectsTheCountTapped() {
        openPinning()

        val counter = compose.counting { compose.clickText("1") }

        compose.onNodeWithText("1").assertIsSelected()
        assertWithinBudget(Interaction.SET_PINS_AT_ONCE_ON_PINNING, counter)
    }

    @Test
    fun backShowsTheLibraryAgain() {
        openPinning()

        val counter =
            compose.counting {
                compose.onNodeWithContentDescription("Back").performClick()
                compose.waitForText(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithText("Nothing to pin").assertDoesNotExist()
        compose.onNodeWithContentDescription("More options").assertIsDisplayed()
        assertWithinBudget(Interaction.BACK_FROM_PINNING, counter)
    }
}
