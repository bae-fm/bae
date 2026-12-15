package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.longClick
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTouchInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.fakecore.FakePlaylistLibrary
import fm.bae.app.fakecore.PlaylistCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the Add to playlist sheet, which a track's menu on the album's page opens, in the
 * app's own activity over a fake core that lists the person's two playlists and records the track added to one.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AddToPlaylistInteractionTest : InteractionOnFake() {
    private val track = twelveDiscTrack(1, 1)
    private val playlists get() = handle.playlists() as FakePlaylistLibrary

    @Before
    fun openTheAlbum() = openAlbum()

    private fun openTheSheet() {
        compose.onNodeWithText(track).performTouchInput { longClick() }
        compose.onNodeWithText("Add to playlist…").performClick()
        compose.waitForIdle()
    }

    @Test
    fun addToPlaylistOpensTheSheetOfThePlaylists() {
        compose.onNodeWithText(track).performTouchInput { longClick() }
        perform(
            Interaction.OPEN_ADD_TO_PLAYLIST,
            action = { compose.onNodeWithText("Add to playlist…").performClick() },
            shows = {
                compose.onNodeWithText("Add to playlist").assertIsDisplayed()
                compose.onNodeWithText("New playlist…").assertIsDisplayed()
                compose.onNodeWithText(LONG_PLAYLIST).assertIsDisplayed()
                compose.onNodeWithText(SHORT_PLAYLIST).assertIsDisplayed()
            },
        )
        assertEquals(emptyList<PlaylistCall>(), playlists.calls)
    }

    @Test
    fun newPlaylistInTheSheetOpensItsDialog() {
        openTheSheet()
        perform(
            Interaction.OPEN_NEW_PLAYLIST_FROM_SHEET,
            action = { compose.onNodeWithText("New playlist…").performClick() },
            shows = {
                compose.onNodeWithText("New playlist").assertIsDisplayed()
                compose.onNodeWithText("Create").assertIsNotEnabled()
            },
        )
        assertEquals(emptyList<PlaylistCall>(), playlists.calls)
    }

    @Test
    fun aTapOnAPlaylistAddsTheTrackToItsEnd() {
        openTheSheet()
        perform(
            Interaction.ADD_TRACK_TO_PLAYLIST,
            action = { compose.onNodeWithText(SHORT_PLAYLIST).performClick() },
            shows = { compose.onNodeWithText("New playlist…").assertDoesNotExist() },
        )
        assertEquals(
            listOf(PlaylistCall.AppendEntry(RunLibrary.shortPlaylist().id, RunLibrary.trackId(1, 1))),
            playlists.calls,
        )
    }
}
