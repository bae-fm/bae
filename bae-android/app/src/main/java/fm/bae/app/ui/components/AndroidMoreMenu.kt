package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.SymbolIcons
import fm.bae.app.ui.work.countsLayout

/**
 * The ⋮ button of a row, with the row's actions in its menu: a row offers its actions here, not as a button of each.
 * [items] gets a function that closes the menu, for an item to call before it acts. [label] names the button to a
 * screen reader: More, or for a row among several, what its menu is about, such as Options for Kitchen.
 */
@Composable
fun AndroidMoreMenu(
    modifier: Modifier = Modifier,
    label: String = stringResource(R.string.more),
    enabled: Boolean = true,
    items: @Composable ColumnScope.(close: () -> Unit) -> Unit,
) {
    var expanded by remember { mutableStateOf(false) }
    Box(modifier = modifier.countsLayout("AndroidMoreMenu")) {
        AndroidIconButton(
            SymbolIcons.MoreVert,
            label,
            onClick = { expanded = true },
            enabled = enabled,
        )
        AndroidMenu(expanded = expanded, onDismissRequest = { expanded = false }) {
            items { expanded = false }
        }
    }
}
