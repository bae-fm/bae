package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import fm.bae.app.ui.components.AndroidTopBar
import fm.bae.app.ui.work.countsLayout

/**
 * An album's, work's, person's or playlist's page: the back arrow in its bar, named [backLabel], with the page's own
 * [actions] at the end and, when it has a [barSubject], its subject's picture and name in the bar as the header, the
 * first item of the list that [listState] scrolls, goes under it. The bar takes a tint once the list has scrolled.
 * The [content] fills the height between the bar and the [nowPlayingBar] and carries its own padding; it scrolls
 * with the [listState] it is given. The bar's title shows at the [barStrength] given, which follows the scroll of
 * the header unless a board states another.
 */
@Composable
internal fun AndroidDetailScreen(
    onBack: () -> Unit,
    backLabel: String,
    nowPlayingBar: @Composable () -> Unit,
    modifier: Modifier = Modifier.fillMaxSize(),
    barSubject: BarSubject? = null,
    listState: LazyListState = rememberLazyListState(),
    barStrength: State<Float> = rememberHeaderGone(listState),
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.(LazyListState) -> Unit,
) {
    Column(modifier = modifier.countsLayout("AndroidDetailScreen")) {
        AndroidTopBar(
            onBack = onBack,
            backLabel = backLabel,
            titleContent = barSubject?.let { subject -> { BarSubjectTitle(subject, barStrength) } },
            tinted = { listState.canScrollBackward },
            actions = actions,
        )
        Column(modifier = Modifier.weight(1f).fillMaxWidth()) { content(listState) }
        nowPlayingBar()
    }
}
