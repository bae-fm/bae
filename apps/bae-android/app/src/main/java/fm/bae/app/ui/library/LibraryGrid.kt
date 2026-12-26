package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.LazyGridScope
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.tooling.preview.Preview
import fm.bae.app.R
import fm.bae.app.creditLineNamed
import fm.bae.app.creditLineText
import fm.bae.app.data.AlbumPageStore
import fm.bae.app.data.ImageStore
import fm.bae.app.data.LocalImageStore
import fm.bae.app.data.TopRowMovedBy
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.ALBUM_CARD_MIN_WIDTH
import fm.bae.app.ui.FollowGridRowsOnScreen
import fm.bae.app.ui.GridRows
import fm.bae.app.ui.PreviewData
import fm.bae.app.ui.PreviewTheme
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.StayAtTop
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

@Composable
internal fun AndroidAlbumGridContainer(
    session: OpenLibrary,
    page: AlbumPageStore,
    gridState: LazyGridState,
    onSelectAlbum: (String) -> Unit,
    modifier: Modifier = Modifier,
    onSelectArtist: (String) -> Unit,
) {
    LibraryPageContent(
        session = session,
        page = page,
        emptyMessage = stringResource(R.string.library_empty_albums),
        modifier = modifier.countsLayout("AndroidAlbumGridContainer"),
    ) {
        AndroidAlbumGrid(
            count = { page.positionCount },
            layout = { if (page.grouped) AlbumGridLayout.Grouped(page.sections) else AlbumGridLayout.Flat },
            rowAt = page::rowAt,
            sectionAt = page::sectionAt,
            gridState = gridState,
            topRowMovedBy = { page.topRowMovedBy },
            onRowsOnScreen = page::reportRowsOnScreen,
            onSelectAlbum = onSelectAlbum,
            onSelectArtist = onSelectArtist,
        )
    }
}

/** How the album grid lays out its albums. The grid's count query reports which layout applies. */
sealed interface AlbumGridLayout {
    /** The artists' groups, in their order; none in a grid without groups. */
    val sections: List<BridgeLibraryBrowseSection>

    /** The albums in one run, each card naming the album's artists. */
    data object Flat : AlbumGridLayout {
        override val sections get() = emptyList<BridgeLibraryBrowseSection>()
    }

    /**
     * The albums by artist under [sections]: each group opens with the artist's header, which stays at the
     * top while the group's albums scroll past it.
     */
    data class Grouped(
        override val sections: List<BridgeLibraryBrowseSection>,
    ) : AlbumGridLayout
}

/**
 * The album grid of [count] albums in [layout], taking its rows by index so the screenshot scenes can render it without
 * a live session. The grid reads the count, the layout and the rows as it lays out. [sectionAt] gives the artist in
 * whose group the row at an index is, null in the flat grid.
 *
 * The grid keeps the line of its first album on screen where it is as albums or artists' headings come or go above
 * it, and stays at its top while it is there. It reports the rows on screen to [onRowsOnScreen], with the
 * [topRowMovedBy] of the value it draws them from, and follows each move of the row the list keeps.
 */
@Composable
fun AndroidAlbumGrid(
    count: () -> Int,
    layout: () -> AlbumGridLayout,
    rowAt: (Int) -> BridgeAlbumAppearance?,
    sectionAt: (Int) -> String?,
    gridState: LazyGridState,
    topRowMovedBy: () -> TopRowMovedBy?,
    onRowsOnScreen: (BridgeRowsOnScreen, TopRowMovedBy?) -> Unit,
    onSelectAlbum: (String) -> Unit,
    onSelectArtist: (String) -> Unit,
) {
    val followed = remember { RowsFollowed() }

    // A card is named by its album, and grouped by its artist too, since an album can be under two artists.
    fun cardKey(index: Int): String =
        rowAt(index)?.let { "album:${sectionAt(index).orEmpty()}:${it.album.id}" } ?: "slot:$index"

    LazyVerticalGrid(
        columns = GridCells.Adaptive(minSize = ALBUM_CARD_MIN_WIDTH),
        state = gridState,
        contentPadding = PaddingValues(ThemeSpace.group),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.fillMaxSize().then(followed.modifier).countsLayout("AndroidAlbumGrid"),
    ) {
        when (val shown = layout()) {
            AlbumGridLayout.Flat -> {
                albumItems(0 until count(), ::cardKey, rowAt, grouped = false, onSelectAlbum)
            }

            is AlbumGridLayout.Grouped -> {
                shown.sections.forEachIndexed { sectionIndex, section ->
                    stickyHeader(key = section.id, contentType = ARTIST_GROUP_HEADER) { index ->
                        AndroidArtistGroupHeading(
                            section = section,
                            pinned = headingPinned(gridState, index),
                            gridPadding = ThemeSpace.group,
                            onClick = { onSelectArtist(section.id) },
                        )
                    }
                    // An artist's albums run to the next artist's first, and the last artist's to the grid's end.
                    val end =
                        shown.sections
                            .getOrNull(sectionIndex + 1)
                            ?.firstPosition
                            ?.toInt() ?: count()
                    albumItems(
                        section.firstPosition.toInt() until end,
                        ::cardKey,
                        rowAt,
                        grouped = true,
                        onSelectAlbum,
                    )
                }
            }
        }
    }
    StayAtTop(gridState, followed) { layout().sections.firstOrNull()?.id to cardKey(0) }
    // Derived, so that a scroll that asks for it builds it only after the headings change.
    val places by remember(layout) { derivedStateOf { GridRows(layout().sections.map { it.firstPosition.toInt() }) } }
    FollowGridRowsOnScreen(
        gridState = gridState,
        followed = followed,
        topRowMovedBy = topRowMovedBy,
        rows = { places },
        isRow = { it.contentType == ALBUM_CARD },
        report = onRowsOnScreen,
    )
}

/** Whether the heading that is the item [index] of the grid is pinned at its top, over cards scrolled under it. */
@Composable
private fun headingPinned(
    gridState: LazyGridState,
    index: Int,
): Boolean {
    val pinned by remember(gridState, index) {
        derivedStateOf {
            gridState.firstVisibleItemIndex > index ||
                (gridState.firstVisibleItemIndex == index && gridState.firstVisibleItemScrollOffset > 0)
        }
    }
    return pinned
}

/** The content type of an artist's header among the grid's album cards. */
private const val ARTIST_GROUP_HEADER = "artist-group-header"

/** The content type of an album's card. */
private const val ALBUM_CARD = "album-card"

private fun LazyGridScope.albumItems(
    positions: IntRange,
    cardKey: (Int) -> String,
    rowAt: (Int) -> BridgeAlbumAppearance?,
    grouped: Boolean,
    onSelectAlbum: (String) -> Unit,
) {
    items(
        positions.count(),
        key = { cardKey(positions.first + it) },
        contentType = { ALBUM_CARD },
    ) { local ->
        val index = positions.first + local
        val row = rowAt(index)
        if (row != null) {
            val context = LocalContext.current
            val line =
                if (grouped) {
                    groupedCardLine(row)
                } else {
                    row.displayArtistLine?.let(context::creditLineText).orEmpty()
                }
            AndroidAlbumTile(
                title = row.album.title,
                line = line,
                cover = row.album.cover,
                unplayable = row.primaryReleaseUnplayable,
                onClick = { onSelectAlbum(row.album.id) },
            )
        } else {
            Spacer(modifier = Modifier.fillMaxWidth().aspectRatio(1f))
        }
    }
}

/** A grouped card's line under an album's title: the year, and the album's other credits when it has any. */
@Composable
private fun groupedCardLine(row: BridgeAlbumAppearance): String {
    val context = LocalContext.current
    val year = row.album.year?.let(context::yearText)
    val creditedWith = row.displayArtistLine?.let(context::creditLineText)
    return when {
        creditedWith == null -> year.orEmpty()
        year == null -> stringResource(R.string.album_credited_with, creditedWith)
        else -> stringResource(R.string.album_year_credited_with, year, creditedWith)
    }
}

@Preview(showBackground = true)
@Composable
private fun AlbumGridCardPreview() {
    PreviewTheme {
        CompositionLocalProvider(LocalImageStore provides ImageStore.unresolved()) {
            val row =
                BridgeAlbumAppearance(
                    album = PreviewData.album(),
                    displayArtistLine = creditLineNamed("Another Artist"),
                    primaryReleaseUnplayable = false,
                )
            AndroidAlbumTile(
                title = row.album.title,
                line = groupedCardLine(row),
                cover = row.album.cover,
                unplayable = row.primaryReleaseUnplayable,
                onClick = {},
                modifier = Modifier.countsLayout("AlbumGridCardPreview"),
            )
        }
    }
}
