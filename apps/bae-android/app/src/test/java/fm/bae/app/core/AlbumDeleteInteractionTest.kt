package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FakeCoreTestApp
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.fakecore.AlbumCall
import fm.bae.app.fakecore.RunLibrary
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with deleting the album from its ⋮ menu, in the app's own activity over a fake core that
 * records the delete call and then lists no album.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = FakeCoreTestApp::class, qualifiers = "w411dp-h914dp")
class AlbumDeleteInteractionTest : InteractionOnFake() {
    private val first = twelveDiscTrack(1, 1)

    @Before
    fun openTheAlbumsPage() = openAlbum()

    @Test
    fun deleteAlbumAsksFirst() {
        compose.openAlbumOptions()
        perform(
            Interaction.ASK_TO_DELETE_ALBUM,
            action = { compose.onNodeWithText("Delete album…").performClick() },
            shows = {
                compose.onNodeWithText("Delete this album?").assertIsDisplayed()
                compose.onNodeWithText("Cancel").assertIsDisplayed()
            },
        )
        assertEquals(emptyList<AlbumCall>(), handle.albums().calls)
    }

    @Test
    fun cancelKeepsTheAlbum() {
        compose.chooseAlbumOption("Delete album…")
        perform(
            Interaction.CANCEL_DELETE_ALBUM,
            action = { compose.onNodeWithText("Cancel").performClick() },
            shows = {
                compose.onNodeWithText("Delete this album?").assertDoesNotExist()
                compose.onNodeWithText(first).assertIsDisplayed()
            },
        )
        assertEquals(emptyList<AlbumCall>(), handle.albums().calls)
    }

    @Test
    fun deleteRemovesTheAlbumFromTheLibrary() {
        compose.chooseAlbumOption("Delete album…")
        perform(
            Interaction.DELETE_ALBUM,
            action = { compose.onNodeWithText("Delete").performClick() },
            shows = {
                compose.waitUntilGone(hasText(first))
                compose.waitUntilGone(hasText(TWELVE_DISC_ALBUM))
                compose.onNodeWithContentDescription("More options").assertIsDisplayed()
            },
        )
        assertEquals(listOf(AlbumCall.DeleteAlbum(RunLibrary.ALBUM_ID)), handle.albums().calls)
    }
}
