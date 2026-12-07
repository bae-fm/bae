package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.components.AndroidTopBar
import fm.bae.app.ui.work.countsLayout

/**
 * An album's, work's, person's or playlist's page: the back arrow in its bar, named [backLabel], with the page's own
 * [actions] at the end and, when it has them, its [titleContent] and a [tinted] bar, over [content], which fills the
 * height between them and carries its own padding, then the [nowPlayingBar].
 */
@Composable
internal fun AndroidDetailScreen(
    onBack: () -> Unit,
    backLabel: String,
    nowPlayingBar: @Composable () -> Unit,
    modifier: Modifier = Modifier.fillMaxSize(),
    titleContent: (@Composable () -> Unit)? = null,
    tinted: () -> Boolean = { false },
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier = modifier.countsLayout("AndroidDetailScreen")) {
        AndroidTopBar(
            onBack = onBack,
            backLabel = backLabel,
            titleContent = titleContent,
            tinted = tinted,
            actions = actions,
        )
        Column(modifier = Modifier.weight(1f).fillMaxWidth(), content = content)
        nowPlayingBar()
    }
}
