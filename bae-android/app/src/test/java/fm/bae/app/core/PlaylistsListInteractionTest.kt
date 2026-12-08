package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onFirst
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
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
 * The person's interactions with the Playlists list and the New playlist dialog, in the app's own activity over the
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
}
