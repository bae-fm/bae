package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's ways of playing from the album's page and its ⋮ menu, in the app's own activity over the real core,
 * which plays the album's silent tracks. [PlaybackBarInteractionTest] tests a tap on a track.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumPlaybackInteractionTest : InteractionOnCore() {
    private val first = twelveDiscTrack(1, 1)

    @Before
    fun openTheAlbumsPage() {
        compose.openAlbum()
        compose.repeatThePlayingTrack()
    }

    /** Plays the first track from its row, and waits until the page marks its row as playing. */
    private fun playTheFirstTrack() {
        compose.onNode(trackRow(first)).performClick()
        compose.waitForIdle()
        compose.waitUntilTheBarPlays(first)
        // The bar names the track while it still loads, when a tap on its row would ask it to play.
        compose.waitUntilShows(hasContentDescription("Pause"))
        compose.waitUntilShows(hasContentDescription("Now playing"))
        compose.awaitThePlaySynced()
    }

    @Test
    fun playStartsTheAlbumFromItsFirstTrack() =
        perform(
            Interaction.PLAY_ALBUM,
            action = { compose.onNodeWithText("Play").performClick() },
            shows = {
                compose.waitUntilTheBarPlays(first)
                compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
            },
        )

    @Test
    fun aTapOnThePlayingTrackPausesIt() {
        playTheFirstTrack()
        perform(
            Interaction.PAUSE_ON_TRACK_ROW,
            action = { compose.onNode(trackRow(first)).performClick() },
            shows = {
                compose.waitUntilShows(hasContentDescription("Play"))
                compose.onNodeWithContentDescription("Paused").assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTapOnThePausedTrackPlaysItOn() {
        playTheFirstTrack()
        compose.onNodeWithContentDescription("Pause").performClick()
        compose.waitForIdle()
        compose.awaitSync()
        perform(
            Interaction.RESUME_ON_TRACK_ROW,
            action = { compose.onNode(trackRow(first)).performClick() },
            shows = { compose.onNodeWithContentDescription("Pause").assertIsDisplayed() },
        )
    }

    @Test
    fun theOptionsButtonOpensTheAlbumsMenu() =
        perform(
            Interaction.OPEN_ALBUM_OPTIONS,
            action = { compose.openAlbumOptions() },
            shows = {
                compose.onNodeWithText("Shuffle").assertIsDisplayed()
                compose.onNodeWithText("Delete album…").assertIsDisplayed()
            },
        )

    @Test
    fun shufflePlaysTheAlbum() {
        compose.openAlbumOptions()
        perform(
            Interaction.SHUFFLE_ALBUM,
            action = { compose.onNodeWithText("Shuffle").performClick() },
            shows = {
                compose.waitUntilTheBarPlays("$TWELVE_DISC_ALBUM Track")
                compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
            },
        )
    }

    @Test
    fun playNextQueuesTheAlbum() {
        compose.openAlbumOptions()
        perform(
            Interaction.PLAY_ALBUM_NEXT,
            action = { compose.onNodeWithText("Play next").performClick() },
            shows = { compose.waitForText("Added 147 tracks to queue") },
        )
    }

    @Test
    fun addToQueueQueuesTheAlbum() {
        compose.openAlbumOptions()
        perform(
            Interaction.ADD_ALBUM_TO_QUEUE,
            action = { compose.onNodeWithText("Add to queue").performClick() },
            shows = { compose.waitForText("Added 147 tracks to queue") },
        )
    }

    @Test
    fun theBackButtonReturnsToTheLibrary() =
        perform(
            Interaction.CLOSE_ALBUM_DETAIL,
            action = { compose.onNodeWithContentDescription("Back to library").performClick() },
            shows = {
                compose.onNodeWithText(first).assertDoesNotExist()
                compose.onNodeWithText(TWELVE_DISC_ALBUM).assertIsDisplayed()
            },
        )
}
