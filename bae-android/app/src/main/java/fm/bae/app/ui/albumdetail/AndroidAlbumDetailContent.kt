package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.appearance.ThemeSpace

/**
 * The album page below its bar: the page's [content] in a list that [state] scrolls, blocks in a column
 * [ThemeSpace.edge] in from the edges. The margin is the list's own padding, so rows scroll under it to the bar's edge
 * as the board's do.
 */
@Composable
internal fun AndroidAlbumDetailContent(
    state: LazyListState,
    content: LazyListScope.() -> Unit,
) {
    LazyColumn(
        state = state,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(ThemeSpace.edge),
        content = content,
    )
}

/** One block of the page: the board spaces them 8 dp apart, while the track rows below touch. */
internal fun LazyListScope.block(content: @Composable () -> Unit) {
    item { Box(modifier = Modifier.padding(bottom = ThemeSpace.related)) { content() } }
}
