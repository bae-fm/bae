package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.SegmentedButton
import androidx.compose.material3.SegmentedButtonDefaults
import androidx.compose.material3.SingleChoiceSegmentedButtonRow
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.appearance.ThemeIcon
import fm.bae.app.ui.appearance.ThemeOpacity
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * Material's single-choice segmented buttons, full width, the [selected] one checked. [label] names the choice over
 * them, in the secondary text, as a form does, and TalkBack reads only the buttons, as each board specifies. A screen
 * whose board has TalkBack read the choice's name draws that name itself and passes no label. [helper] says what the
 * chosen option means, under the buttons in smaller secondary text.
 */
@Composable
internal fun AndroidSegmentedControl(
    options: List<String>,
    selected: Int,
    onSelect: (Int) -> Unit,
    modifier: Modifier = Modifier,
    label: String? = null,
    helper: String? = null,
) {
    Column(
        modifier = modifier.countsLayout("AndroidSegmentedControl"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        // The column draws the label above the buttons, and TalkBack skips it.
        label?.let {
            Text(
                text = it,
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.clearAndSetSemantics {},
            )
        }
        val edge = BaeTheme.colors.hairlineStrong
        val text = MaterialTheme.colorScheme.onSurface
        // The chosen segment is the accent's tint beside its check; the pill is outlined in the strong hairline.
        val colors =
            SegmentedButtonDefaults.colors(
                activeContainerColor = MaterialTheme.colorScheme.primary.copy(alpha = ThemeOpacity.tint),
                activeContentColor = text,
                activeBorderColor = edge,
                inactiveContainerColor = Color.Transparent,
                inactiveContentColor = text,
                inactiveBorderColor = edge,
            )
        SingleChoiceSegmentedButtonRow(modifier = Modifier.fillMaxWidth()) {
            options.forEachIndexed { index, option ->
                SegmentedButton(
                    selected = index == selected,
                    onClick = { onSelect(index) },
                    shape = SegmentedButtonDefaults.itemShape(index = index, count = options.size),
                    colors = colors,
                    icon = {
                        SegmentedButtonDefaults.Icon(
                            active = index == selected,
                            activeContent = {
                                Icon(
                                    SymbolIcons.Check,
                                    contentDescription = null,
                                    modifier = Modifier.size(ThemeIcon.medium),
                                )
                            },
                        )
                    },
                    // Material draws the chosen segment above the others, which lists it last in the semantics tree;
                    // the reading order is the segments' order on screen.
                    modifier = Modifier.semantics { traversalIndex = index.toFloat() },
                ) {
                    Text(option)
                }
            }
        }
        helper?.let {
            Text(text = it, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
        }
    }
}
