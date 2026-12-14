package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import java.io.File

/**
 * The person's interactions with pinning the album's release and unpinning it from its page, in the app's own
 * activity over the real core, whose library keeps its files in storage in memory.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumPinInteractionTest : InteractionOnCore() {
    @Before
    fun openTheAlbumsPage() = compose.openAlbum()

    /** Holds every pin in the queue, so the page keeps showing that the release waits. */
    private fun pausePinning() = compose.onLibrary("pausing pinning") { it.transfersArea.setDownloadsPaused(true) }

    /** Lets the queued pins run again. */
    private fun resumePinning() = compose.onLibrary("resuming pinning") { it.transfersArea.setDownloadsPaused(false) }

    /** Pins the release and waits until the menu offers to unpin it. */
    private fun pinTheRelease() {
        compose.chooseAlbumOption("Pin")
        compose.openAlbumOptions()
        compose.waitForText("Unpin")
    }

    /** The folder of the library's store that a pin writes the release's files into. */
    private fun pinnedFilesFolder(): File =
        compose.activity.filesDir
            .resolve(".bae/stores")
            .listFiles()
            .orEmpty()
            .map { it.resolve("cache") }
            .single { it.isDirectory }

    /** Pins the release while its files can't be written, which fails, then lets them be written again. */
    private fun failAPin() {
        val folder = pinnedFilesFolder()
        check(folder.setWritable(false)) { "$folder stays writable" }
        try {
            compose.chooseAlbumOption("Pin")
            compose.waitForText("Could not pin")
        } finally {
            check(folder.setWritable(true)) { "$folder stays read-only" }
        }
    }

    /** Opens the menu again, which a test does after it counts, and checks that it offers [item]. */
    private fun menuOffers(item: String) {
        compose.openAlbumOptions()
        compose.waitForText(item)
    }

    private fun askToUnpin() {
        pinTheRelease()
        compose.clickText("Unpin")
    }

    @Test
    fun pinQueuesTheRelease() {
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
    }

    @Test
    fun cancelTakesTheQueuedPinOff() {
        pausePinning()
        compose.chooseAlbumOption("Pin")
        compose.waitForText("Queued to pin")
        perform(
            Interaction.CANCEL_ALBUM_PIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.waitUntilGone(hasText("Queued to pin")) },
        )
        menuOffers("Pin")
    }

    @Test
    fun retryPinsTheReleaseAfterAFailure() {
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
    }

    @Test
    fun cancelTakesTheFailedPinOff() {
        failAPin()
        perform(
            Interaction.CANCEL_FAILED_ALBUM_PIN,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = { compose.waitUntilGone(hasText("Could not pin")) },
        )
        menuOffers("Pin")
    }

    @Test
    fun unpinAsksFirst() {
        pinTheRelease()
        perform(
            Interaction.ASK_TO_UNPIN,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = {
                compose.onNodeWithText("Unpin this release?").assertIsDisplayed()
                compose.onNodeWithText("Do not show this again").assertIsDisplayed()
            },
        )
    }

    @Test
    fun theBoxStopsTheAskingWhenTicked() {
        askToUnpin()
        perform(
            Interaction.TICK_STOP_ASKING_TO_UNPIN,
            action = { compose.onNodeWithText("Do not show this again").performClick() },
            shows = { compose.onNodeWithText("Do not show this again").assertIsOn() },
        )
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
    }

    @Test
    fun unpinWithTheBoxTickedStopsTheAsking() {
        askToUnpin()
        compose.clickText("Do not show this again")
        compose.clickText("Unpin")
        pinTheRelease()
        perform(
            Interaction.UNPIN_ALBUM_WITHOUT_ASKING,
            action = { compose.onNodeWithText("Unpin").performClick() },
            shows = { compose.onNodeWithText("Unpin this release?").assertDoesNotExist() },
        )
        menuOffers("Pin")
    }
}
