package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.defaultMinSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.requiredSize
import androidx.compose.foundation.selection.selectable
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.RadioButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.work.countsLayout

/**
 * One choice of several in a dialog: Material's radio button with its [label],
 * the whole row selectable. Exactly one of a dialog's rows is [checked].
 */
@Composable
internal fun AndroidRadio(
    label: String,
    checked: Boolean,
    onClick: () -> Unit,
    modifier: Modifier = Modifier,
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .defaultMinSize(minHeight = MIN_HEIGHT)
                .selectable(selected = checked, role = Role.RadioButton, onClick = onClick)
                .countsLayout("AndroidRadio"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.edge),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        // Material pads its 20dp ring by 2dp each side; the 20dp box draws the ring edge to edge, as the board does.
        RadioButton(selected = checked, onClick = null, modifier = Modifier.requiredSize(RING_SIZE))
        Text(text = label, style = ThemeText.androidRowTitle.style, color = MaterialTheme.colorScheme.onSurface)
    }
}

private val MIN_HEIGHT = 48.dp
private val RING_SIZE = 20.dp
