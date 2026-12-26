package fm.bae.app.ui.components

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.semantics.clearAndSetSemantics
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.ui.work.countsLayout

/**
 * The space of a list's row that the list has not read yet, so that the list builds no more places than its screen
 * fits: the row's [padding] around room for its [picture], when it has one, and its text [lines], [lineGap] apart.
 * The placeholder draws nothing, and TalkBack finds nothing in it. The file of each kind of row has that row's
 * placeholder.
 */
@Composable
fun AndroidPlaceholderRow(
    padding: PaddingValues,
    picture: Dp?,
    modifier: Modifier = Modifier,
    linesModifier: Modifier = Modifier,
    lineGap: Dp = 0.dp,
    lines: @Composable ColumnScope.() -> Unit,
) {
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .clearAndSetSemantics {}
                .padding(padding)
                .countsLayout("AndroidPlaceholderRow"),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        picture?.let { Spacer(Modifier.size(it)) }
        Column(modifier = linesModifier, verticalArrangement = Arrangement.spacedBy(lineGap), content = lines)
    }
}

/** An empty line of a placeholder, as tall as one line of text in [style]. */
@Composable
fun PlaceholderLine(
    style: TextStyle,
    modifier: Modifier = Modifier,
) {
    Text(text = "", style = style, modifier = modifier.countsLayout("PlaceholderLine"))
}
