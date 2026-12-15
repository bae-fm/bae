package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ArtistPageStore
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.flow.distinctUntilChanged
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion

@Composable
internal fun rememberArtistPage(
    session: OpenLibrary,
    sortCriterion: BridgeArtistSortCriterion,
): ArtistPageStore {
    val page = session.browserPages.artists
    val screenRows = rememberScreenRows()
    // The list closes only when the screen leaves: another order opens beside the one the page draws.
    DisposableEffect(page) { onDispose(page::deactivate) }
    LaunchedEffect(page, sortCriterion) {
        page.screenRows = screenRows
        page.activate(sortCriterion)
    }
    return page
}

@Composable
internal fun ArtistListContent(
    session: OpenLibrary,
    page: ArtistPageStore,
    listState: LazyListState,
    modifier: Modifier = Modifier,
    onSelectArtist: (String) -> Unit,
) {
    LibraryPageContent(
        session = session,
        page = page,
        emptyMessage = stringResource(R.string.library_empty_artists),
        modifier = modifier.countsLayout("ArtistListContent"),
    ) {
        LaunchedEffect(page, listState) {
            snapshotFlow {
                val visible = listState.layoutInfo.visibleItemsInfo
                (visible.firstOrNull()?.index ?: 0) to (visible.lastOrNull()?.index ?: 0)
            }.distinctUntilChanged().collect { (first, last) ->
                page.reportVisibleRange(first, last)
            }
        }
        val context = LocalContext.current
        LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
            items(page.totalCount, key = { index -> page.rowAt(index)?.personId ?: "artist-slot-$index" }) { index ->
                page.rowAt(index)?.let { artist ->
                    AndroidLibraryRow(
                        title = artist.name,
                        subtitle = context.coreString(artist.countLine),
                        art = artist.image,
                        missing = artist.image == null,
                        onClick = { onSelectArtist(artist.personId) },
                    )
                }
            }
        }
    }
}
