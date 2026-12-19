package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A screen: its bar, with the [title], the way back named by [backLabel] (a Close ✕ for a screen that [closes] a
 * task), and the screen's own [actions] at the end, over [content] in a column of [modifier]'s shape.
 */
@Composable
fun AndroidScreen(
    title: String,
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    backLabel: String = stringResource(R.string.back),
    closes: Boolean = false,
    actions: @Composable RowScope.() -> Unit = {},
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier = modifier.countsLayout("AndroidScreen")) {
        AndroidTopBar(onBack = onBack, title = title, backLabel = backLabel, closes = closes, actions = actions)
        content()
    }
}

/**
 * A screen's bar, as the design draws it: 64 dp on the page's own colour, the back button, whose accessibility label
 * is [backLabel], then the [title] if the screen has one, or the [titleContent] a page draws in its place, and at
 * the end the screen's own [actions]. A [tinted] bar takes the tint Material gives a bar once content is under it;
 * the bar reads [tinted] only when it draws.
 */
@Composable
fun AndroidTopBar(
    onBack: () -> Unit,
    modifier: Modifier = Modifier,
    title: String? = null,
    backLabel: String = stringResource(R.string.back),
    titleContent: (@Composable () -> Unit)? = null,
    tinted: () -> Boolean = { false },
    closes: Boolean = false,
    actions: @Composable RowScope.() -> Unit = {},
) {
    val tint = MaterialTheme.colorScheme.surfaceContainer
    val page = MaterialTheme.colorScheme.background
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .drawBehind { drawRect(if (tinted()) tint else page) }
                .height(64.dp)
                .padding(horizontal = ThemeSpace.inline)
                .countsLayout("AndroidTopBar"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        AndroidIconButton(if (closes) SymbolIcons.Close else SymbolIcons.ArrowBack, backLabel, onClick = onBack)
        if (title != null) {
            Text(text = title, style = ThemeText.androidBarTitle.style)
        }
        // The title takes the width the back button and the actions leave, so a long title never pushes the actions
        // out of the bar.
        Box(modifier = Modifier.weight(1f), contentAlignment = Alignment.CenterStart) { titleContent?.invoke() }
        actions()
    }
}
