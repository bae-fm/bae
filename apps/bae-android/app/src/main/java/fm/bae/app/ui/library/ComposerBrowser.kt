package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.data.ComposerPageStore
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.FollowPageRows
import fm.bae.app.ui.RowsFollowed
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidLibraryRowPlaceholder
import fm.bae.app.ui.rememberScreenRows
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion

@Composable
internal fun rememberComposerPage(
    session: OpenLibrary,
    sortCriterion: BridgeComposerSortCriterion,
): ComposerPageStore {
    val page = session.browserPages.composers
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
internal fun ComposerListContent(
    session: OpenLibrary,
    page: ComposerPageStore,
    listState: LazyListState,
    modifier: Modifier = Modifier,
    onSelectComposer: (String) -> Unit,
) {
    LibraryPageContent(
        session = session,
        page = page,
        emptyMessage = stringResource(R.string.library_empty_composers),
        modifier = modifier.countsLayout("ComposerListContent"),
    ) {
        val followed = remember { RowsFollowed() }
        FollowPageRows(page, listState, followed)
        val context = LocalContext.current
        LazyColumn(state = listState, modifier = Modifier.fillMaxSize().then(followed.modifier)) {
            items(
                count = page.positionCount,
                key = { index -> page.rowAt(index)?.personId ?: "composer-slot-$index" },
            ) { index ->
                val composer = page.rowAt(index)
                if (composer == null) {
                    AndroidLibraryRowPlaceholder()
                } else {
                    AndroidLibraryRow(
                        title = composer.name,
                        subtitle = context.coreString(composer.countLine),
                        art = composer.image,
                        missing = composer.image == null,
                        onClick = { onSelectComposer(composer.personId) },
                    )
                }
            }
        }
    }
}
