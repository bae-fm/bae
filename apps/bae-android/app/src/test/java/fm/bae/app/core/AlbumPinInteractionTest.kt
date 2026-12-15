package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasText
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

/**
 * The person's interactions with pinning the album's release and unpinning it from its page, in the app's own
 * activity over a fake core that answers the release's pin state and records each pin call.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumPinInteractionTest : InteractionOnFake() {
    private val release = "rel-run-album"
    private val pinning get() = handle.pinning

    /** Opens the album's page with its release offered to pin, and [pinned] or not. */
    private fun openTheAlbumsPage(pinned: Boolean = false) {
        openLibrary()
        pinning.offer(release, TWELVE_DISC_ALBUM, isPinned = pinned)
        compose.clickText(TWELVE_DISC_ALBUM)
    }

    /** Holds every pin in the queue, so the page keeps showing that the release waits. */
    private fun pausePinning() {
        pinning.pause(true)
        compose.waitForIdle()
    }

    /** Lets the queued pins run again. */
    private fun resumePinning() {
        pinning.pause(false)
        compose.waitForIdle()
    }

    /** Pins the release while pins fail, which the page shows as a failed pin, then lets pins succeed again. */
    private fun failAPin() {
        pinning.failure = "No space left on the device"
        compose.chooseAlbumOption("Pin")
        compose.waitForText("Could not pin")
        pinning.failure = null
    }

    /** Opens the menu again, which a test does after it counts, and checks that it offers [item]. */
    private fun menuOffers(item: String) {
        compose.openAlbumOptions()
        compose.waitForText(item)
    }

    /** Asks to unpin the pinned release, and waits for the question. */
    private fun askToUnpin() {
        openTheAlbumsPage(pinned = true)
        compose.chooseAlbumOption("Unpin")
        compose.waitForText("Unpin this release?")
    }

    private fun assertCalls(vararg calls: PinCall) = assertEquals(calls.toList(), pinning.calls)

    @Test
    fun pinQueuesTheRelease() {
        openTheAlbumsPage()
        pausePinning()
        compose.openAlbumOptions()
        perform(
            Interaction.PIN_ALBUM,
            action = { compose.onNodeWithText("Pin").performClick() },
            shows = {
                compose.waitForText("Queued to pin")
                compose.onNodeWithText("Cancel").assertIsDisplayed()
            },
        )
        assertCalls(PinCall.QueuePins(listOf(release)))
    }

    @Test
    fun cancelTakesTheQueuedPinOff() {
        openTheAlbumsPage()
        pausePinning()
        compose.chooseAlbumOption("Pin")
        compose.waitForText("Queued to pin")
        perform(
            Interaction.CANCEL_ALBUM_PIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.waitUntilGone(hasText("Queued to pin")) },
        )
        menuOffers("Pin")
        assertCalls(PinCall.QueuePins(listOf(release)), PinCall.CancelDownload(release))
    }

    @Test
    fun retryPinsTheReleaseAfterAFailure() {
        openTheAlbumsPage()
        failAPin()
        // A running pin changes state on its own time, so the count stops at the queued pin.
        pausePinning()
        perform(
            Interaction.RETRY_ALBUM_PIN,
            action = { compose.onNodeWithText("Retry").performClick() },
            shows = {
                compose.waitForText("Queued to pin")
                compose.onNodeWithText("Could not pin").assertDoesNotExist()
            },
        )
        resumePinning()
        menuOffers("Unpin")
        assertCalls(PinCall.QueuePins(listOf(release)), PinCall.RetryDownload(release))
    }

    @Test
    fun cancelTakesTheFailedPinOff() {
        openTheAlbumsPage()
        failAPin()
        perform(
            Interaction.CANCEL_FAILED_ALBUM_PIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.waitUntilGone(hasText("Could not pin")) },
        )
        menuOffers("Pin")
        assertCalls(PinCall.QueuePins(listOf(release)), PinCall.CancelDownload(release))
    }

    @Test
    fun unpinAsksFirst() {
        openTheAlbumsPage(pinned = true)
        compose.openAlbumOptions()
        perform(
            Interaction.ASK_TO_UNPIN,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = {
                compose.onNodeWithText("Unpin this release?").assertIsDisplayed()
                compose.onNodeWithText("Do not show this again").assertIsDisplayed()
            },
        )
        assertCalls()
    }

    @Test
    fun theBoxStopsTheAskingWhenTicked() {
        askToUnpin()
        perform(
            Interaction.TICK_STOP_ASKING_TO_UNPIN,
            action = { compose.onNodeWithText("Do not show this again").performClick() },
            shows = { compose.onNodeWithText("Do not show this again").assertIsOn() },
        )
        assertCalls()
        assertEquals(emptyList<Boolean>(), handle.settings.askBeforeUnpinningCalls)
    }

    @Test
    fun cancelKeepsTheReleasePinnedAndTheAsking() {
        askToUnpin()
        compose.clickText("Do not show this again")
        perform(
            Interaction.CANCEL_UNPIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.onNodeWithText("Unpin this release?").assertDoesNotExist() },
        )
        compose.chooseAlbumOption("Unpin")
        compose.onNodeWithText("Unpin this release?").assertIsDisplayed()
        assertCalls()
        assertEquals(emptyList<Boolean>(), handle.settings.askBeforeUnpinningCalls)
    }

    @Test
    fun unpinInTheQuestionUnpinsTheRelease() {
        askToUnpin()
        perform(
            Interaction.UNPIN_ALBUM,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = { compose.waitUntilGone(hasText("Unpin this release?")) },
        )
        menuOffers("Pin")
        assertCalls(PinCall.UnpinReleases(listOf(release)))
        assertEquals(emptyList<Boolean>(), handle.settings.askBeforeUnpinningCalls)
    }

    @Test
    fun unpinWithTheBoxTickedStopsTheAsking() {
        askToUnpin()
        compose.clickText("Do not show this again")
        compose.clickText("Unpin")
        compose.waitUntilGone(hasText("Unpin this release?"))
        // The release is unpinned, so pin it again for the second Unpin to meet the page with no question to ask.
        compose.chooseAlbumOption("Pin")
        compose.openAlbumOptions()
        compose.waitForText("Unpin")
        perform(
            Interaction.UNPIN_ALBUM_WITHOUT_ASKING,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = { compose.onNodeWithText("Unpin this release?").assertDoesNotExist() },
        )
        menuOffers("Pin")
        assertEquals(listOf(false), handle.settings.askBeforeUnpinningCalls)
        assertCalls(
            PinCall.UnpinReleases(listOf(release)),
            PinCall.QueuePins(listOf(release)),
            PinCall.UnpinReleases(listOf(release)),
        )
    }
}
