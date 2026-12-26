package fm.bae.app.shots

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.components.AndroidContentUnavailable
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.library.AlbumGridLayout
import fm.bae.app.ui.library.AndroidAlbumGrid
import fm.bae.app.ui.library.AndroidLibraryScreen
import fm.bae.app.ui.library.AndroidLibraryViewMenu
import fm.bae.app.ui.library.LibraryBrowserMode
import fm.bae.app.ui.library.LibraryBrowserState
import fm.bae.app.ui.library.ListPlaceholder
import org.junit.Test
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_shared.BridgeAlbumAppearance

/** The shots of the library screen's views and its now playing bar, staged as the albums screen is. */
class LibraryAlbumShots : BaeBoardShot() {
    @Test
    fun androidLibraryAlbumsNotOnThisDevice() =
        shot("android.library.albums.not-on-this-device") {
            ScreenScene {
                PlayingLibraryScreen(
                    albums = listOf(boardAlbums.first().copy(primaryReleaseUnplayable = true)) + boardAlbums.drop(1),
                    nowPlayingBar = { Bar(playingNorthbound) },
                )
            }
        }

    @Test
    fun androidLibraryAlbums() = shot("android.library.albums") { ScreenScene { PlayingLibraryScreen() } }

    @Test
    fun androidLibraryAlbumsEmpty() =
        shot("android.library.albums.empty") {
            ScreenScene {
                // An empty library has played nothing, so it has no bar.
                LibraryViewScene(nowPlayingBar = {}) {
                    ListPlaceholder {
                        AndroidContentUnavailable(
                            stringResource(R.string.library_empty_albums),
                        )
                    }
                }
            }
        }

    @Test
    fun androidLibraryAlbumsGrouped() = shot("android.library.albums.grouped") { ScreenScene { GroupedLibrary(coldAssassinsAndBrell) } }

    /** Scrolled into the second artist's group, a pixel past its header, so the header is pinned and the bar slim. */
    @Test
    fun androidLibraryAlbumsGroupedScrolled() =
        shot("android.library.albums.grouped-scrolled") {
            ScreenScene {
                val above = coldAssassinsAndBrell.first()
                val secondHeader = above.albums.size + 1
                GroupedLibrary(
                    listOf(above) + quillAndFen,
                    remember { LibraryBrowserState().apply { gridState.requestScrollToItem(secondHeader, 1) } },
                )
            }
        }

    @Test
    fun androidLibraryAlbumsNoCovers() =
        shot("android.library.albums.no-covers") {
            ScreenScene {
                PlayingLibraryScreen(
                    albums =
                        boardAlbums.mapIndexed { index, row ->
                            if (index in UNCOVERED) row.copy(album = row.album.copy(cover = null)) else row
                        },
                )
            }
        }

    @Test
    fun androidLibraryAlbumsScrolled() =
        shot("android.library.albums.scrolled") {
            ScreenScene {
                val offset = with(LocalDensity.current) { SCROLL_OFFSET.roundToPx() }
                PlayingLibraryScreen(
                    remember { LibraryBrowserState().apply { gridState.requestScrollToItem(SCROLL_ITEM, offset) } },
                    albums = boardAlbums + moreAlbums,
                )
            }
        }

    @Test
    fun androidLibraryArtists() =
        shot("android.library.artists") {
            ScreenScene {
                LibraryViewScene(LibraryBrowserMode.ARTISTS) {
                    NamedRows(
                        listOf(
                            Triple("Juno Vale", "3 albums", true),
                            Triple("Mara Quill", "24 albums", true),
                            Triple("Northlight String Quartet", "1 album", true),
                            Triple("Odile Fen", "2 albums", true),
                            Triple("Tomas Brell", "1 album", true),
                        ),
                    )
                }
            }
        }

    @Test
    fun androidLibraryArtistsEmpty() =
        shot("android.library.artists.empty") {
            ScreenScene {
                LibraryViewScene(LibraryBrowserMode.ARTISTS) {
                    ListPlaceholder { AndroidContentUnavailable(stringResource(R.string.library_empty_artists)) }
                }
            }
        }

    @Test
    fun androidLibraryComposers() =
        shot("android.library.composers") {
            ScreenScene {
                LibraryViewScene(LibraryBrowserMode.COMPOSERS) {
                    NamedRows(
                        listOf(
                            Triple("Ada Lindqvist", "3 works", true),
                            Triple("Ines Varga", "1 work", true),
                            Triple("Mara Quill", "31 works", true),
                            Triple("Odile Fen", "3 works", true),
                            Triple("Pell Marsh", "1 work", true),
                            Triple("Tomas Brell", "2 works", true),
                        ),
                    )
                }
            }
        }

    @Test
    fun androidLibraryComposersEmpty() =
        shot("android.library.composers.empty") {
            ScreenScene {
                LibraryViewScene(LibraryBrowserMode.COMPOSERS) {
                    ListPlaceholder { AndroidContentUnavailable(stringResource(R.string.library_empty_composers)) }
                }
            }
        }

    @Test
    fun androidLibraryViewMenu() =
        shot("android.library.view-menu") {
            ScreenScene {
                val state = remember { LibraryBrowserState() }
                Box(modifier = Modifier.fillMaxSize()) {
                    PlayingLibraryScreen(state = state)
                    OpenMenu(top = VIEW_MENU_TOP, end = VIEW_MENU_END_PADDING) { AndroidLibraryViewMenu(state) }
                }
            }
        }

    @Test
    fun androidPlaybackBarNothingPlayed() =
        shot("android.playback.bar.nothing-played") { ScreenScene { PlayingLibraryScreen(nowPlayingBar = {}) } }

    @Test
    fun androidPlaybackBarSideEnded() =
        shot("android.playback.bar.side-ended") {
            InPlaceDialogScene(behind = { PlayingLibraryScreen(nowPlayingBar = { Bar(playing, isPlaying = false) }) }) {
                sidePauseDialogParts(PreviewData.sidePausePrompt(ShotClock.moment(SIDE_COUNTDOWN_SECONDS)))
            }
        }

    @Test
    fun androidPlaybackBarValuesFailed() =
        shot("android.playback.bar.values-failed") {
            ScreenScene {
                PlayingLibraryScreen(
                    nowPlayingBar = {
                        Bar(playing, failure = DisplayError("Could not read what is playing."))
                    },
                )
            }
        }

    @Test
    fun androidPlaybackBarWaitingOnCloud() =
        shot("android.playback.bar.waiting-on-cloud") {
            ScreenScene { PlayingLibraryScreen(nowPlayingBar = { Bar(startingFromStorage) }) }
        }
}

/** The library screen on [mode], with the bar playing and [content] in the view's place. */
@Composable
private fun LibraryViewScene(
    mode: LibraryBrowserMode = LibraryBrowserMode.ALBUMS,
    nowPlayingBar: @Composable () -> Unit = { Bar(playing) },
    content: @Composable () -> Unit,
) {
    val state = remember { LibraryBrowserState().apply { this.mode = mode } }
    Covers {
        AndroidLibraryScreen(
            state = state,
            onShuffleLibrary = {},
            onLibraries = {},
            person = { BoardLibraryPerson(state) },
            syncActivity = {},
            nowPlayingBar = nowPlayingBar,
        ) { modifier -> Box(modifier) { content() } }
    }
}

/** The Artists or Composers view's rows: each name over its count, with the person's picture when [picture] says so. */
@Composable
private fun NamedRows(rows: List<Triple<String, String, Boolean>>) {
    LazyColumn(modifier = Modifier.fillMaxSize()) {
        items(rows) { (name, count, picture) ->
            AndroidLibraryRow(
                title = name,
                subtitle = count,
                art = if (picture) PreviewData.imageRef(name) else null,
                missing = !picture,
                onClick = {},
            )
        }
    }
}

/** An artist's group of the grouped boards: the artist, then each album's title and year. */
private class Group(
    val artist: String,
    val albums: List<Pair<String, Int>>,
)

/** The albums grouped by artist, each artist's albums under their heading, as [groups] lists them. */
@Composable
private fun GroupedLibrary(
    groups: List<Group>,
    state: LibraryBrowserState = remember { LibraryBrowserState() },
) {
    val ordered: List<BridgeAlbumAppearance> =
        groups.flatMap { group ->
            group.albums.map { (title, year) ->
                BridgeAlbumAppearance(
                    PreviewData.album(
                        id = title,
                        title = title,
                        year = year,
                        artistNames = group.artist,
                        cover = PreviewData.imageRef(title),
                    ),
                    false,
                    null,
                )
            }
        }
    var position = 0uL
    val sections =
        groups.map { group ->
            BridgeLibraryBrowseSection(
                group.artist,
                group.artist,
                PreviewData.imageRef(group.artist),
                position,
                group.albums.size.toULong(),
                List(group.albums.size) { false },
            ).also { position += group.albums.size.toULong() }
        }
    Covers {
        AndroidLibraryScreen(
            state = state,
            onShuffleLibrary = {},
            onLibraries = {},
            person = { BoardLibraryPerson(state) },
            syncActivity = {},
            nowPlayingBar = { Bar(playing) },
        ) { modifier ->
            Box(modifier) {
                AndroidAlbumGrid(
                    count = ordered::size,
                    layout = { AlbumGridLayout.Grouped(sections) },
                    rowAt = ordered::get,
                    sectionAt = { null },
                    gridState = state.gridState,
                    topRowMovedBy = { null },
                    onRowsOnScreen = { _, _ -> },
                    onSelectAlbum = {},
                    onSelectArtist = {},
                )
            }
        }
    }
}

private val coldAssassinsAndBrell =
    listOf(
        Group("The Cold Assassins", listOf("Paper Lanterns" to 1971, "Long Weekend" to 1976, "Late Arrivals" to 1974)),
        Group("Tomas Brell", listOf("Small Hours" to 1965)),
    )

private val quillAndFen =
    listOf(
        Group("Mara Quill", listOf("Low Tide Hours" to 1992, "Field Recordings" to 1979, "Northbound" to 1974, "Driftwood" to 1972)),
        Group("Odile Fen", listOf("Copper Sky" to 1972, "Winter Kitchen" to 1971)),
    )

private val UNCOVERED = setOf(1, 2, 5)
private val SCROLL_OFFSET = 0.dp
private const val SCROLL_ITEM = 2
private const val SIDE_COUNTDOWN_SECONDS = 12L
private val VIEW_MENU_TOP = 52.dp
private val VIEW_MENU_END_PADDING = 303.dp

/** Albums under the boards' eight, so that a scrolled library has rows left to scroll to. */
private val moreAlbums =
    listOf("Late Arrivals" to "The Cold Assassins", "Northbound" to "Mara Quill").mapIndexed { index, (title, artist) ->
        val album = PreviewData.album(id = "more${index + 1}", title = title, artistNames = artist, cover = PreviewData.imageRef(title))
        BridgeAlbumAppearance(album, false, album.artistLine)
    }
