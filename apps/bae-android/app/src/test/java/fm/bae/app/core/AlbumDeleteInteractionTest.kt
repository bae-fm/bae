package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollToNode
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.FIRST_PART
import fm.bae.app.OTHER_SUITE_ALBUM
import fm.bae.app.SuiteFakeApp
import fm.bae.app.fakecore.AlbumCall
import fm.bae.app.fakecore.SuiteLibrary
import fm.bae.app.suiteTrack
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/**
 * The person's interactions with deleting the album from its ⋮ menu, in the app's own activity over a fake core that
 * records the delete call and then lists no album. The album's details show under its tracks.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SuiteFakeApp::class, qualifiers = "w411dp-h914dp")
class AlbumDeleteInteractionTest : InteractionOnFake() {
    private val first = suiteTrack(OTHER_SUITE_ALBUM, 1)

    @Before
    fun openTheAlbumsPage() = openAlbum(OTHER_SUITE_ALBUM)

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
        compose.list().performScrollToNode(hasText(FIRST_PART))
        compose.waitForIdle()
        compose.chooseAlbumOption("Delete album…")
        // The delete's answer waits for the test, so the page stays to be looked at.
        answers.hold("deleteAlbum")
        perform(
            Interaction.DELETE_ALBUM,
            action = {
                compose.onNodeWithText("Delete").performClick()
                compose.waitForIdle()
                // The reads have answered that the library holds no such album, and the page shows what it showed.
                compose.onNodeWithText(FIRST_PART, useUnmergedTree = true).assertIsDisplayed()
                compose.onNodeWithContentDescription("Album options").assertIsDisplayed()
                assertTrue(answers.handOnHeld("deleteAlbum"))
            },
            shows = {
                compose.waitUntilGone(hasText(first))
                compose.waitUntilGone(hasText(OTHER_SUITE_ALBUM))
                compose.onNodeWithContentDescription("More options").assertIsDisplayed()
            },
        )
        assertEquals(listOf(AlbumCall.DeleteAlbum(SuiteLibrary.ALBUM_ID)), handle.albums().calls)
    }
}
