package fm.bae.app.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import fm.bae.app.ui.work.countsLayout

/**
 * A card whose first row is the [label] (with a [summary] under it), `expand_more` at its end when
 * closed and `expand_less` when [open]; tapping it calls [onToggle]. When open, [content] (rows of the
 * same card) follows it.
 */
@Composable
internal fun AndroidDisclosure(
    label: String,
    open: Boolean,
    onToggle: () -> Unit,
    modifier: Modifier = Modifier,
    summary: String? = null,
    content: @Composable () -> Unit,
) {
    AndroidCard(modifier = modifier.countsLayout("AndroidDisclosure")) {
        AndroidRow(
            title = label,
            subtitle = summary,
            onClick = onToggle,
            icon = if (open) RowIcon.EXPAND_LESS else RowIcon.EXPAND_MORE,
        )
        if (open) content()
    }
}
