package fm.bae.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.layout.layout
import androidx.compose.ui.node.Ref
import androidx.compose.ui.semantics.getTextLayoutResult
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.text
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.drawText
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.constrain
import kotlin.math.roundToInt

/**
 * Text that the node under this modifier sizes and draws itself, so that a new value of what [boxSize] or [layoutAt]
 * reads composes nothing. [boxSize] gives the size of the text's box within the node's constraints, which clamp it,
 * [layoutAt] lays out the present text at the box's width, and [words] gives the words that a screen reader reads.
 */
@Composable
fun Modifier.drawnText(
    words: () -> String,
    boxSize: (Constraints) -> IntSize,
    layoutAt: (width: Int) -> TextLayoutResult,
): Modifier {
    val boxWidth = remember { Ref<Int>() }
    return semantics {
        text = AnnotatedString(words())
        // As a Text does, the node gives the layout that it is drawn with.
        getTextLayoutResult { results -> boxWidth.value?.let { results.add(layoutAt(it)) } ?: false }
    }.layout { measurable, constraints ->
        val size = constraints.constrain(boxSize(constraints))
        boxWidth.value = size.width
        // The drawing below belongs to what this modifier measures, so it is measured and placed.
        val placeable = measurable.measure(Constraints.fixed(size.width, size.height))
        layout(size.width, size.height) { placeable.place(0, 0) }
    }.drawBehind { drawText(layoutAt(size.width.roundToInt())) }
}
