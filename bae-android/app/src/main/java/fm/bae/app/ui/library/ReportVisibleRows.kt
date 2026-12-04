package fm.bae.app.ui.library

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.snapshotFlow
import fm.bae.app.data.ListBrowserPageStore
import kotlinx.coroutines.flow.distinctUntilChanged

/** Tells [page] which rows show, so core reads the window around them. The summary line is row 0. */
@Composable
internal fun ReportVisibleRows(
    page: ListBrowserPageStore<*, *>,
    listState: LazyListState,
) {
    LaunchedEffect(page, listState) {
        snapshotFlow {
            val visible = listState.layoutInfo.visibleItemsInfo.mapNotNull { it.key as? Int }
            (visible.firstOrNull() ?: 0) to (visible.lastOrNull() ?: 0)
        }.distinctUntilChanged()
            .collect { (first, last) -> page.reportVisibleRange(first, last) }
    }
}
