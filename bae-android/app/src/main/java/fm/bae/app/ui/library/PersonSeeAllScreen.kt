package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import fm.bae.app.OpenLibrary
import fm.bae.app.data.ListPageState
import fm.bae.app.data.PersonSectionRequest
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import kotlinx.coroutines.flow.distinctUntilChanged

/**
 * One section of a person's page, whole: the section's rows in the page's place, titled with the section's name and
 * the person's, read in windows as they scroll on screen.
 */
@Composable
internal fun PersonSeeAllScreen(
    session: OpenLibrary,
    seeAll: PersonSeeAll,
    onBack: () -> Unit,
    backLabel: String,
    onSelectAlbum: (String) -> Unit,
    onSelectWork: (String) -> Unit,
) {
    val rows = remember(session) { session.browserPages.personSection() }
    val screenRows = rememberScreenRows()
    val request = PersonSectionRequest(seeAll.artistId, seeAll.section)
    DisposableEffect(rows, request) {
        rows.screenRows = screenRows
        rows.activate(request)
        onDispose { rows.deactivate() }
    }
    val listState = rememberLazyListState()
    LaunchedEffect(rows, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo
            (visible.firstOrNull()?.index ?: 0) to (visible.lastOrNull()?.index ?: 0)
        }.distinctUntilChanged().collect { (first, last) -> rows.reportVisibleRange(first, last) }
    }
    AndroidScreen(title = seeAll.title, onBack = onBack, backLabel = backLabel, modifier = Modifier.fillMaxSize()) {
        val failure = (rows.state as? ListPageState.Failed)?.error
        if (failure != null) {
            AndroidNotice(
                error = failure.error,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge),
                action = failure.error.retryAction(onClick = failure.onRetry),
                look = NoticeLook.QUIET,
            )
        } else {
            LazyColumn(state = listState, modifier = Modifier.fillMaxSize()) {
                items(
                    count = rows.totalCount,
                    key = { index -> rows.rowAt(index)?.key ?: "see-all-slot-$index" },
                ) { index ->
                    rows.rowAt(index)?.let { PersonRowContent(it, onSelectAlbum, onSelectWork) }
                }
            }
        }
    }
}
