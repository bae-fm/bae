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
 * The album page below its bar: the page's [content] in a list that [state] scrolls. The list pads only its top and
 * foot, so rows scroll under the bar's edge as the board's do; each block and track pads its own sides
 * [ThemeSpace.edge], and the release's details span the screen's width.
 */
@Composable
internal fun AndroidAlbumDetailContent(
    state: LazyListState,
    content: LazyListScope.() -> Unit,
) {
    LazyColumn(
        state = state,
        modifier = Modifier.fillMaxSize(),
        contentPadding = PaddingValues(vertical = ThemeSpace.edge),
        content = content,
    )
}

/** One block of the page: the board spaces them 8 dp apart, while the track rows below touch. */
internal fun LazyListScope.block(content: @Composable () -> Unit) {
    item { PageBlock(content) }
}

/** What [block] draws, for an item that draws a block only some of the time. */
@Composable
internal fun PageBlock(content: @Composable () -> Unit) {
    Box(modifier = Modifier.padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = ThemeSpace.related)) {
        content()
    }
}
