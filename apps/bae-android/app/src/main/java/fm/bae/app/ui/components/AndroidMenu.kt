package fm.bae.app.ui.components

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.DropdownMenu
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MenuDefaults
import androidx.compose.material3.ProvideTextStyle
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.State
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.alpha
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.layout.layout
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.offset
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * A dropdown menu as the design draws it: as wide as its widest item (its rows are [AndroidMenuEntry]s, which
 * have no least width), 4dp corners on the elevated colour and 8 dp above and below its items unless [shape],
 * [shadowElevation] and [verticalPadding] say a board draws it otherwise, its items' words medium 14 over a 20 line,
 * where Material's are regular 16. The menu reads [expanded] itself, so a composable that only has a menu does not
 * run again when the menu opens or closes.
 */
@Composable
fun AndroidMenu(
    expanded: State<Boolean>,
    onDismissRequest: () -> Unit,
    modifier: Modifier = Modifier,
    shape: Shape = AndroidMenuShape,
    shadowElevation: Dp = MenuDefaults.ShadowElevation,
    verticalPadding: Dp = AndroidMenuVerticalPadding,
    content: @Composable ColumnScope.() -> Unit,
) {
    DropdownMenu(
        expanded = expanded.value,
        onDismissRequest = onDismissRequest,
        modifier = modifier.trimmedEnds(AndroidMenuVerticalPadding - verticalPadding).countsLayout("AndroidMenu"),
        shape = shape,
        containerColor = androidMenuColor(),
        shadowElevation = shadowElevation,
    ) {
        AndroidMenuItemStyle(content)
    }
}

/**
 * Cuts [cut] off the top and the bottom of the menu's column. Material's `DropdownMenu` puts 8 dp above and below
 * its items and takes no other value.
 */
private fun Modifier.trimmedEnds(cut: Dp) =
    layout { measurable, constraints ->
        val end = cut.roundToPx()
        val column = measurable.measure(constraints.offset(vertical = 2 * end))
        layout(column.width, column.height - 2 * end) { column.place(0, -end) }
    }

/**
 * The words of a menu's items as the design draws them, in the label style. A menu item sets its words in
 * Material's body large, so the menu's own is that style.
 */
@Composable
fun ColumnScope.AndroidMenuItemStyle(content: @Composable ColumnScope.() -> Unit) {
    val typography = MaterialTheme.typography
    MaterialTheme(typography = typography.copy(bodyLarge = ThemeText.androidLabel.style)) { content() }
}

/** One action of a menu: a tap closes the menu with [close], then runs [onClick]. */
@Composable
fun AndroidMenuAction(
    label: String,
    close: () -> Unit,
    onClick: () -> Unit,
) {
    AndroidMenuEntry(
        text = { Text(label) },
        onClick = {
            close()
            onClick()
        },
        modifier = Modifier.countsLayout("AndroidMenuAction"),
    )
}

/**
 * One row of a menu, as wide as its words need: a menu is as wide as its longest item, so unlike Material's
 * `DropdownMenuItem`, whose rows are at least 112 dp wide, a short menu has no empty space after its items. The
 * words are in the menu's item style, [contentPadding] insets them, [trailingIcon] ends the row, and a disabled row
 * is dimmed unless [dimmed] says the row colours its own words.
 */
@Composable
fun AndroidMenuEntry(
    text: @Composable () -> Unit,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
    enabled: Boolean = true,
    dimmed: Boolean = !enabled,
    contentPadding: PaddingValues = PaddingValues(horizontal = MENU_ITEM_EDGE),
    trailingIcon: (@Composable () -> Unit)? = null,
) {
    Row(
        modifier =
            modifier
                .clickable(enabled = enabled, onClick = onClick)
                .fillMaxWidth()
                .heightIn(min = MENU_ITEM_MIN_HEIGHT)
                .padding(contentPadding)
                .alpha(if (dimmed) DISABLED_ALPHA else 1f)
                .countsLayout("AndroidMenuEntry"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onSurface) {
            ProvideTextStyle(ThemeText.androidLabel.style) {
                Box(modifier = Modifier.weight(1f)) { text() }
            }
        }
        trailingIcon?.let { icon ->
            CompositionLocalProvider(LocalContentColor provides MaterialTheme.colorScheme.onSurfaceVariant) {
                Box(modifier = Modifier.padding(start = MENU_ITEM_EDGE)) { icon() }
            }
        }
    }
}

private val MENU_ITEM_MIN_HEIGHT = 48.dp
private val MENU_ITEM_EDGE = 12.dp

/** A group's name over its items, in the secondary colour; a screen reader announces it as a heading. */
@Composable
fun AndroidMenuHeading(text: String) {
    Text(
        text = text,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier =
            Modifier
                .padding(horizontal = ThemeSpace.group, vertical = ThemeSpace.inline)
                .semantics { heading() }
                .countsLayout("AndroidMenuHeading"),
    )
}

/** The line between a menu's groups, with the menu spacing above and below it. */
@Composable
fun AndroidMenuDivider() =
    AndroidDivider(
        modifier = Modifier.padding(vertical = ThemeSpace.related).countsLayout("AndroidMenuDivider"),
    )

/** The menu's corners. */
val AndroidMenuShape = RoundedCornerShape(4.dp)

/** The space above and below a menu's items, which Material's `DropdownMenu` sets. */
val AndroidMenuVerticalPadding = 8.dp

/** The menu's colour. */
@Composable
fun androidMenuColor() = MaterialTheme.colorScheme.surfaceContainerHigh
