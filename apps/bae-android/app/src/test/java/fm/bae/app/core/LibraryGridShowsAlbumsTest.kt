package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseFakeApp
import fm.bae.app.COLD_ARTIST
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.SECOND_NEWEST_ALBUM
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField

/**
 * The library's screen, which the app opens over a fake core that lists twelve albums: its grid draws each album with
 * its artist, the newest first, from one read of the grid's rows and one of its count.
 */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryGridShowsAlbumsTest : InteractionOnFake() {
    @Test
    fun theAlbumGridShowsTheLibrarysAlbums() {
        openLibrary(NEWEST_ALBUM)

        compose.onNodeWithText(NEWEST_ALBUM).assertIsDisplayed()
        compose.onAllNodesWithText(COLD_ARTIST)[0].assertIsDisplayed()
        compose.assertReadsBefore(NEWEST_ALBUM, SECOND_NEWEST_ALBUM)

        // The grid starts newest first, flat, and asks for no other list.
        val grid =
            handle
                .albums()
                .listsOpened
                .filterIsInstance<BridgeAlbumsList.AlbumGrid>()
                .first()
        assertEquals(BridgeSortField.DATE_ADDED, grid.sort.first().field)
        assertEquals(BridgeSortDirection.DESCENDING, grid.sort.first().direction)
        assertEquals(false, grid.groupByArtist)
    }
}
