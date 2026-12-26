package fm.bae.app.ui.library

import androidx.annotation.StringRes
import androidx.compose.foundation.lazy.grid.LazyGridState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import fm.bae.app.R
import fm.bae.app.data.AlbumPageStore
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.rememberScreenSlots
import kotlinx.coroutines.flow.distinctUntilChanged
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion

/** The library's views, in the order the heading's menu lists them. */
enum class LibraryBrowserMode(
    @StringRes val label: Int,
) {
    ALBUMS(R.string.library_mode_albums),
    ARTISTS(R.string.library_mode_artists),
    COMPOSERS(R.string.library_mode_composers),
}

/** Reports the album grid's parameters and visible rows to the session-owned
 * page store. The store owns subscriptions, page data, merge, and errors. */
@Composable
internal fun rememberLibraryPage(
    session: OpenLibrary,
    sortCriterion: BridgeSortCriterion,
    groupByArtist: Boolean,
    gridState: LazyGridState,
): AlbumPageStore {
    val page = session.browserPages.albums
    val screenSlots = rememberScreenSlots()
    // The list closes only when the screen leaves: another order or grouping opens beside the one the page draws.
    DisposableEffect(page) { onDispose(page::deactivate) }
    LaunchedEffect(page, sortCriterion, groupByArtist) {
        page.screenRows = screenSlots
        page.activate(sortCriterion, groupByArtist)
    }
    LaunchedEffect(page, gridState, sortCriterion, groupByArtist) {
        snapshotFlow {
            // Album keys are their list positions; artist headings have string keys.
            val visible = gridState.layoutInfo.visibleItemsInfo.mapNotNull { it.key as? Int }
            Triple(visible.firstOrNull() ?: 0, visible.lastOrNull() ?: 0, page.totalCount)
        }.distinctUntilChanged()
            .collect { (first, last, total) ->
                // The grid keys its cards by position, so it keeps no album.
                if (total > 0) {
                    page.reportRowsOnScreen(BridgeRowsOnScreen(first.toULong(), last.toULong(), keepsTopRow = false))
                }
            }
    }
    return page
}
