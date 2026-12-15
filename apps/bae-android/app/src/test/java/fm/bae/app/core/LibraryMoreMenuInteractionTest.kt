package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BrowseFakeApp
import fm.bae.app.COLD_ARTIST
import fm.bae.app.HARBOR_ARTIST
import fm.bae.app.HARBOR_COMPOSER
import fm.bae.app.MARA_ARTIST
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.OLDEST_ALBUM
import fm.bae.app.SECOND_OLDEST_ALBUM
import fm.bae.app.VALE_COMPOSER
import fm.bae.app.fakecore.BrowseLibrary
import fm.bae.app.playback.playbackValues
import fm.bae.app.playback.playingState
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeArtistSortField
import uniffi.bae_bridge_albums.BridgeComposerSortField
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField

/** Each interaction with the library's ⋮ menu but Libraries, in the app's own activity on a fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BrowseFakeApp::class, qualifiers = "w411dp-h914dp")
class LibraryMoreMenuInteractionTest : InteractionOnFake() {
    private fun lastList() = library.albums().listsOpened.last()

    private fun lastGrid() = lastList() as BridgeAlbumsList.AlbumGrid

    @Test
    fun aSortChoiceSortsTheAlbums() {
        openLibrary(NEWEST_ALBUM)

        perform(
            Interaction.SORT_ALBUMS,
            action = { compose.chooseInMoreMenu("Title") },
            shows = {
                compose.assertReadsBefore(OLDEST_ALBUM, "Stone Ladle Garden")
                compose.onNodeWithText("Sort by").assertDoesNotExist()
                assertEquals(BridgeSortField.TITLE, lastGrid().sort.first().field)
            },
        )
    }

    @Test
    fun theDirectionItemReversesTheAlbumsSort() {
        openLibrary(NEWEST_ALBUM)

        perform(
            Interaction.REVERSE_ALBUM_SORT,
            action = { compose.chooseInMoreMenu("Descending") },
            shows = {
                compose.assertReadsBefore(OLDEST_ALBUM, SECOND_OLDEST_ALBUM)
                assertEquals(BridgeSortDirection.ASCENDING, lastGrid().sort.first().direction)
            },
        )
    }

    @Test
    fun groupByArtistGroupsTheAlbumsUnderTheirArtists() {
        openLibrary(NEWEST_ALBUM)

        perform(
            Interaction.GROUP_BY_ARTIST,
            action = { compose.chooseInMoreMenu("Group by artist") },
            shows = {
                compose.onNodeWithText(HARBOR_ARTIST).assertIsDisplayed()
                assertEquals(true, lastGrid().groupByArtist)
            },
        )
    }

    @Test
    fun aSortChoiceSortsTheArtists() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseView("Albums", "Artists")

        perform(
            Interaction.SORT_ARTISTS,
            action = { compose.chooseInMoreMenu("Albums") },
            shows = {
                compose.assertReadsBefore(COLD_ARTIST, MARA_ARTIST)
                assertEquals(BridgeArtistSortField.ALBUM_COUNT, (lastList() as BridgeAlbumsList.Artists).sort.first().field)
            },
        )
    }

    @Test
    fun theDirectionItemReversesTheArtistsSort() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseView("Albums", "Artists")

        perform(
            Interaction.REVERSE_ARTIST_SORT,
            action = { compose.chooseInMoreMenu("Ascending") },
            shows = {
                compose.assertReadsBefore(COLD_ARTIST, HARBOR_ARTIST)
                assertEquals(BridgeSortDirection.DESCENDING, (lastList() as BridgeAlbumsList.Artists).sort.first().direction)
            },
        )
    }

    @Test
    fun aSortChoiceSortsTheComposers() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseView("Albums", "Composers")

        perform(
            Interaction.SORT_COMPOSERS,
            action = { compose.chooseInMoreMenu("Works") },
            shows = {
                compose.assertReadsBefore(VALE_COMPOSER, HARBOR_COMPOSER)
                assertEquals(BridgeComposerSortField.WORK_COUNT, (lastList() as BridgeAlbumsList.Composers).sort.first().field)
            },
        )
    }

    @Test
    fun theDirectionItemReversesTheComposersSort() {
        openLibrary(NEWEST_ALBUM)
        compose.chooseView("Albums", "Composers")

        perform(
            Interaction.REVERSE_COMPOSER_SORT,
            action = { compose.chooseInMoreMenu("Ascending") },
            shows = {
                compose.assertReadsBefore(VALE_COMPOSER, HARBOR_COMPOSER)
                assertEquals(BridgeSortDirection.DESCENDING, (lastList() as BridgeAlbumsList.Composers).sort.first().direction)
            },
        )
    }

    @Test
    fun shuffleLibraryPlaysTheLibrary() {
        openLibrary(NEWEST_ALBUM)
        val song = "$NEWEST_ALBUM Song 1"

        perform(
            Interaction.SHUFFLE_LIBRARY,
            action = {
                compose.onNodeWithContentDescription("More options").performClick()
                compose.waitForIdle()
                compose.onNodeWithText("Settings").assertDoesNotExist()
                compose.clickText("Shuffle library")
                library.playback.playbackValues.deliver(
                    playbackValues(
                        playingState(
                            trackId = BrowseLibrary.trackId(NEWEST_ALBUM),
                            title = song,
                            albumId = BrowseLibrary.albumId(NEWEST_ALBUM),
                            releaseId = BrowseLibrary.releaseId(NEWEST_ALBUM),
                            albumTitle = NEWEST_ALBUM,
                        ),
                    ),
                )
            },
            shows = {
                compose.onNode(hasContentDescription("Now playing, $song", substring = true)).assertIsDisplayed()
                assertEquals(1, library.playback.libraryShuffledCount)
            },
        )
    }
}
