package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isEnabled
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.PinCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeAwaitedOriginal
import uniffi.bae_bridge_shared.BridgeOriginalProblem

/**
 * Each interaction with the Pinning screen and its rows, in the app's own activity over a fake core that answers the
 * download queue and records each pin call.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class DownloadsInteractionTest : InteractionOnFake() {
    private val release = "rel-run-album"
    private val pinning get() = handle.pinning

    /** The original that the release's pin waits for, missing on the computer that keeps the library. */
    private val original =
        BridgeAwaitedOriginal(
            fileName = "01 Harbor Lights.flac",
            problem = BridgeOriginalProblem.MISSING,
            computer = "Studio Mac",
        )

    /** Opens the library with the run's album queued to pin while the queue is paused, so the Activity button shows it. */
    private fun queueAPausedPin() {
        openLibrary()
        pinning.offer(release, TWELVE_DISC_ALBUM)
        pinning.queued(release)
        pinning.pause(true)
        compose.waitForIdle()
    }

    /** Clicks the control described as [description], and waits for the app to settle. */
    private fun clickDescribed(description: String) {
        compose.onNodeWithContentDescription(description).performClick()
        compose.waitForIdle()
    }

    private fun openPinning() {
        queueAPausedPin()
        clickDescribed("Activity")
        compose.clickText("Pinning")
        compose.waitForText("Queued to pin")
    }

    private fun assertCalls(vararg calls: PinCall) = assertEquals(calls.toList(), pinning.calls)

    @Test
    fun thePinningLineOpensTheQueue() {
        queueAPausedPin()
        clickDescribed("Activity")

        perform(
            Interaction.OPEN_PINNING,
            action = { compose.clickText("Pinning") },
            shows = { compose.waitForText("Queued to pin") },
        )

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertIsDisplayed()
        compose.onNodeWithText("Resume").assertIsDisplayed()
        assertCalls()
    }

    @Test
    fun resumePinsTheQueuedRelease() {
        openPinning()

        perform(
            Interaction.RESUME_PINNING,
            action = { compose.clickText("Resume") },
            shows = { compose.waitForText("Nothing to pin") },
        )

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        assertCalls(PinCall.SetDownloadsPaused(false))
    }

    @Test
    fun retryQueuesAPinThatWaitsForAnOriginal() {
        openPinning()
        pinning.waitFor(original, release)
        compose.waitForText("Waiting to pin")
        compose.onNodeWithText("01 Harbor Lights.flac is missing on Studio Mac.").assertIsDisplayed()

        perform(
            Interaction.RETRY_WAITING_PIN,
            // The screen's own Retry, for failed pins, is off.
            action = { compose.onNode(hasText("Retry") and isEnabled()).performClick() },
            shows = { compose.waitForText("Queued to pin") },
        )

        compose.onNodeWithText("Waiting to pin").assertDoesNotExist()
        assertCalls(PinCall.RetryDownload(release))
    }

    @Test
    fun cancelTakesThePinOutOfTheQueue() {
        openPinning()

        perform(
            Interaction.CANCEL_PIN,
            action = { clickDescribed("Cancel") },
            shows = { compose.waitForText("Nothing to pin") },
        )

        compose.onNodeWithText(TWELVE_DISC_ALBUM).assertDoesNotExist()
        compose.onNodeWithText("Resume").assertIsDisplayed()
        assertCalls(PinCall.CancelDownload(release))
    }

    @Test
    fun pinsAtOnceSelectsTheCountTapped() {
        openPinning()

        perform(
            Interaction.SET_PINS_AT_ONCE_ON_PINNING,
            action = { compose.clickText("1") },
            shows = { compose.onNodeWithText("1").assertIsSelected() },
        )

        assertEquals(listOf(1u), handle.settings.maxConcurrentDownloadsCalls)
        assertCalls()
    }

    @Test
    fun backShowsTheLibraryAgain() {
        openPinning()

        perform(
            Interaction.BACK_FROM_PINNING,
            action = {
                clickDescribed("Back")
                compose.waitForText(TWELVE_DISC_ALBUM)
            },
            shows = {
                compose.onNodeWithText("Nothing to pin").assertDoesNotExist()
                compose.onNodeWithContentDescription("More options").assertIsDisplayed()
            },
        )
        assertCalls()
    }
}
