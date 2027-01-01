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
import fm.bae.app.ui.work.AlbumPinInteraction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.BridgeAwaitedOriginal
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeOriginalProblem

private const val FULL_DISK_CAUSE = "No space left on device (os error 28)"

/**
 * The person's interactions with pinning the album's release and unpinning it from its page, in the app's own
 * activity over a fake core that answers the release's pin state and records each pin call.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumPinInteractionTest : InteractionOnFake() {
    private val release = "rel-run-album"
    private val pinning get() = handle.pinning

    /** The original that the release's pin waits for, missing on the computer that keeps the library. */
    private val original =
        BridgeAwaitedOriginal(
            fileName = "01 Harbor Lights.flac",
            problem = BridgeOriginalProblem.MISSING,
            computer = "Studio Mac",
        )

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
        pinning.failure = BridgeException.Diagnostic(BridgeErrorCategory.DiskFull, FULL_DISK_CAUSE)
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
            AlbumPinInteraction.PIN_ALBUM,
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
            AlbumPinInteraction.CANCEL_ALBUM_PIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.waitUntilGone(hasText("Queued to pin")) },
        )
        menuOffers("Pin")
        assertCalls(PinCall.QueuePins(listOf(release)), PinCall.CancelDownload(release))
    }

    @Test
    fun detailsShowsWhyThePinFailed() {
        openTheAlbumsPage()
        failAPin()
        perform(
            AlbumPinInteraction.SHOW_ALBUM_PIN_FAILURE_DETAILS,
            action = { compose.onNodeWithText("Details").performClick() },
            // The causes panel leads with the category's line, which the notice's own title leaves out.
            shows = { compose.waitForText("There is no space left. Free up some space.\n$FULL_DISK_CAUSE") },
        )
        assertCalls(PinCall.QueuePins(listOf(release)))
    }

    @Test
    fun retryPinsTheReleaseAfterAFailure() {
        openTheAlbumsPage()
        failAPin()
        // A running pin changes state on its own time, so the count stops at the queued pin.
        pausePinning()
        perform(
            AlbumPinInteraction.RETRY_ALBUM_PIN,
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
    fun retryPinsAReleaseThatWaitsForAnOriginal() {
        openLibrary()
        pinning.offer(release, TWELVE_DISC_ALBUM)
        pinning.queued(release)
        pinning.waitFor(original, release)
        // A running pin changes state on its own time, so the count stops at the queued pin.
        pausePinning()
        compose.clickText(TWELVE_DISC_ALBUM)
        compose.waitForText("Waiting to pin")
        compose.onNodeWithText("01 Harbor Lights.flac is missing on Studio Mac.").assertIsDisplayed()
        perform(
            AlbumPinInteraction.RETRY_WAITING_ALBUM_PIN,
            action = { compose.onNodeWithText("Retry").performClick() },
            shows = {
                compose.waitForText("Queued to pin")
                compose.onNodeWithText("Waiting to pin").assertDoesNotExist()
            },
        )
        assertCalls(PinCall.RetryDownload(release))
    }

    @Test
    fun cancelTakesTheFailedPinOff() {
        openTheAlbumsPage()
        failAPin()
        perform(
            AlbumPinInteraction.CANCEL_FAILED_ALBUM_PIN,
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
            AlbumPinInteraction.ASK_TO_UNPIN,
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
            AlbumPinInteraction.TICK_STOP_ASKING_TO_UNPIN,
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
            AlbumPinInteraction.CANCEL_UNPIN,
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
            AlbumPinInteraction.UNPIN_ALBUM,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = { compose.waitUntilGone(hasText("Unpin this release?")) },
        )
        menuOffers("Pin")
        assertCalls(PinCall.UnpinReleases(listOf(release)))
        assertEquals(emptyList<Boolean>(), handle.settings.askBeforeUnpinningCalls)
    }

    @Test
    fun anUnpinThatRanOnNoReleaseSaysSo() {
        askToUnpin()
        pinning.unpinRunsOnNothing = true
        perform(
            AlbumPinInteraction.UNPIN_ALBUM_THAT_RAN_ON_NOTHING,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = { compose.waitForText("Nothing changed. This action no longer applies to what you chose.") },
        )
        assertCalls(PinCall.UnpinReleases(listOf(release)))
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
            AlbumPinInteraction.UNPIN_ALBUM_WITHOUT_ASKING,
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
