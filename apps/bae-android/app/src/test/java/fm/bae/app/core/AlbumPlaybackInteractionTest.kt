package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.QueueCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's ways of playing from the album's page and its ⋮ menu, in the app's own activity over a fake core that
 * plays the album's tracks and records each play and queue call. [PlaybackBarInteractionTest] tests a tap on a
 * track.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumPlaybackInteractionTest : InteractionOnFake() {
    private val first = twelveDiscTrack(1, 1)
    private val playback get() = handle.playback

    @Before
    fun openTheAlbumsPage() = openAlbum()

    /** Plays the first track from its row, and waits until the page marks its row as playing. */
    private fun playTheFirstTrack() {
        compose.onNode(trackRow(first)).performClick()
        compose.waitForIdle()
        compose.waitUntilTheBarPlays(first)
        compose.waitUntilShows(hasContentDescription("Pause"))
        compose.waitUntilShows(hasContentDescription("Now playing"))
    }

    @Test
    fun playStartsTheAlbumFromItsFirstTrack() {
        perform(
            Interaction.PLAY_ALBUM,
            action = { compose.onNodeWithText("Play").performClick() },
            shows = {
                compose.waitUntilTheBarPlays(first)
                compose.onNodeWithContentDescription("Pause").assertIsDisplayed()
            },
        )
        assertEquals(listOf(Triple(RunLibrary.RELEASE_ID, null, false)), playback.playReleaseCalls)
    }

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
        assertEquals(1, playback.pauseCount)
    }

    @Test
    fun aTapOnThePausedTrackPlaysItOn() {
        playTheFirstTrack()
        compose.onNodeWithContentDescription("Pause").performClick()
        compose.waitForIdle()
        perform(
            Interaction.RESUME_ON_TRACK_ROW,
            action = { compose.onNode(trackRow(first)).performClick() },
            shows = { compose.onNodeWithContentDescription("Pause").assertIsDisplayed() },
        )
        assertEquals(1, playback.resumeCount)
    }

    @Test
    fun theOptionsButtonOpensTheAlbumsMenu() {
        perform(
            Interaction.OPEN_ALBUM_OPTIONS,
            action = { compose.openAlbumOptions() },
            shows = {
                compose.onNodeWithText("Shuffle").assertIsDisplayed()
                compose.onNodeWithText("Delete album…").assertIsDisplayed()
            },
        )
        assertEquals(emptyList<Triple<String, String?, Boolean>>(), playback.playReleaseCalls)
    }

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
        assertEquals(listOf(Triple(RunLibrary.RELEASE_ID, null, true)), playback.playReleaseCalls)
    }

    @Test
    fun playNextQueuesTheAlbum() {
        compose.openAlbumOptions()
        perform(
            Interaction.PLAY_ALBUM_NEXT,
            action = { compose.onNodeWithText("Play next").performClick() },
            shows = { compose.waitForText("Added 147 tracks to queue") },
        )
        assertEquals(listOf(QueueCall.AddReleaseNext(RunLibrary.RELEASE_ID)), playback.queueCalls)
    }

    @Test
    fun addToQueueQueuesTheAlbum() {
        compose.openAlbumOptions()
        perform(
            Interaction.ADD_ALBUM_TO_QUEUE,
            action = { compose.onNodeWithText("Add to queue").performClick() },
            shows = { compose.waitForText("Added 147 tracks to queue") },
        )
        assertEquals(listOf(QueueCall.AddReleaseToQueue(RunLibrary.RELEASE_ID)), playback.queueCalls)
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
