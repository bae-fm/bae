package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with the Playlists list and its New playlist dialog, in the app's own activity over the
 * real core.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class PlaylistsListInteractionTest : InteractionOnCore() {
    @Before
    fun openTheLibrary() = openLibrary()

    private fun openPlaylists() = chooseFromPersonMenu("Playlists")

    @Test
    fun choosingPlaylistsInThePersonsMenuListsThePlaylists() {
        compose.onNodeWithContentDescription("Your menu").performClick()
        perform(
            Interaction.OPEN_PLAYLISTS,
            action = { compose.onNodeWithText("Playlists").performClick() },
            shows = {
                compose.onNodeWithText(LONG_PLAYLIST).assertIsDisplayed()
                compose.onNode(hasText(SHORT_PLAYLIST) and hasText("1 track", substring = true)).assertIsDisplayed()
                compose.onNode(hasText(LONG_PLAYLIST) and hasText("3 tracks", substring = true)).assertIsDisplayed()
                compose.onNodeWithText("New playlist").assertIsDisplayed()
            },
        )
    }

    @Test
    fun aTapOnAPlaylistOpensItsPage() {
        openPlaylists()
        perform(
            Interaction.OPEN_PLAYLIST,
            action = { compose.onNodeWithText(LONG_PLAYLIST).performClick() },
            shows = {
                compose.onNodeWithText(twelveDiscTrack(1, 1)).assertIsDisplayed()
                compose.onNodeWithText(twelveDiscTrack(1, 3)).assertIsDisplayed()
                compose.onNodeWithText("Play").assertIsDisplayed()
            },
        )
    }

    private fun openNewPlaylist() {
        openPlaylists()
        compose.clickText("New playlist")
    }

    @Test
    fun newPlaylistAsksForItsNameAndWhoSeesIt() {
        openPlaylists()
        perform(
            Interaction.OPEN_NEW_PLAYLIST,
            action = { compose.onNodeWithText("New playlist").performClick() },
            shows = {
                compose.onNodeWithText("Name").assertIsDisplayed()
                compose.onNodeWithText("Only you see this playlist.").assertIsDisplayed()
                compose.onNodeWithText("Create").assertIsNotEnabled()
            },
        )
    }

    @Test
    fun choosingEveryoneSaysThatTheLibrarySeesThePlaylist() {
        openNewPlaylist()
        perform(
            Interaction.CHOOSE_PLAYLIST_SHARING,
            action = { compose.onNodeWithText("Everyone").performClick() },
            shows = {
                compose.onNodeWithText(EVERYONE_NOTE).assertIsDisplayed()
                compose.onNodeWithText("Only you see this playlist.").assertDoesNotExist()
            },
        )
    }

    @Test
    fun cancelLeavesThePlaylistsAsTheyWere() {
        openNewPlaylist()
        compose.onNodeWithText("Name").performTextInput(NEW_PLAYLIST)
        compose.waitForIdle()
        perform(
            Interaction.CANCEL_NEW_PLAYLIST,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText("Create").assertDoesNotExist()
                compose.onNodeWithText(NEW_PLAYLIST).assertDoesNotExist()
                compose.onNodeWithText(LONG_PLAYLIST).assertIsDisplayed()
            },
        )
    }

    @Test
    fun createMakesThePlaylistAndOpensItsPage() {
        openNewPlaylist()
        compose.onNodeWithText("Name").performTextInput(NEW_PLAYLIST)
        compose.clickText("Everyone")
        perform(
            Interaction.CREATE_PLAYLIST,
            action = { compose.onNodeWithText("Create").performClick() },
            shows = {
                compose.onNodeWithText("Create").assertDoesNotExist()
                compose.onNodeWithContentDescription("Playlist options").assertIsDisplayed()
            },
        )
        // The page's Edit dialog starts on what Create wrote.
        compose.onNodeWithContentDescription("Playlist options").performClick()
        compose.clickText("Edit playlist…")
        compose.onNode(hasSetTextAction() and hasText(NEW_PLAYLIST)).assertIsDisplayed()
        compose.onNodeWithText(EVERYONE_NOTE).assertIsDisplayed()
    }

    private companion object {
        const val NEW_PLAYLIST = "Running"
        const val EVERYONE_NOTE =
            "Everyone in the library sees this playlist and can play it. Only you can change it."
    }
}
