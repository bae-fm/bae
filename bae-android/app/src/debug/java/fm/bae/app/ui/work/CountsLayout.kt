package fm.bae.app.ui.work

import android.view.View
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onPlaced
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.node.LayoutModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntSize

/**
 * Counts each measure, placement and intrinsic size question of the node this modifier ends, under [name], the
 * composable whose root node it is. It passes each request to the node unchanged, and answers an intrinsic question
 * by asking the node, never through a trial measure.
 */
fun Modifier.countsLayout(name: String): Modifier = this then CountsLayoutElement(name)

/** [onSizeChanged], with each run of [action] counted under [name], the composable that passes it. */
fun Modifier.countsOnSizeChanged(
    name: String,
    action: (IntSize) -> Unit,
): Modifier =
    onSizeChanged {
        WorkCounter.running?.calledBack(name)
        action(it)
    }

/** [onGloballyPositioned], with each run of [action] counted under [name], the composable that passes it. */
fun Modifier.countsOnGloballyPositioned(
    name: String,
    action: (LayoutCoordinates) -> Unit,
): Modifier =
    onGloballyPositioned {
        WorkCounter.running?.calledBack(name)
        action(it)
    }

/** [onPlaced], with each run of [action] counted under [name], the composable that passes it. */
fun Modifier.countsOnPlaced(
    name: String,
    action: (LayoutCoordinates) -> Unit,
): Modifier =
    onPlaced {
        WorkCounter.running?.calledBack(name)
        action(it)
    }

/** Counts a measure of [view] under its class's name, in the counter that runs. */
internal fun countsViewMeasure(view: View) {
    WorkCounter.running?.measured(view.javaClass.simpleName)
}

/** Counts a layout of [view] under its class's name, in the counter that runs. */
internal fun countsViewLayout(view: View) {
    WorkCounter.running?.placed(view.javaClass.simpleName)
}

private data class CountsLayoutElement(
    val name: String,
) : ModifierNodeElement<CountsLayoutNode>() {
    override fun create() = CountsLayoutNode(name)

    override fun update(node: CountsLayoutNode) {
        node.name = name
    }

    override fun InspectorInfo.inspectableProperties() {
        this.name = "countsLayout"
        properties["name"] = this@CountsLayoutElement.name
    }
}

private class CountsLayoutNode(
    var name: String,
) : Modifier.Node(),
    LayoutModifierNode {
    override fun MeasureScope.measure(
        measurable: Measurable,
        constraints: Constraints,
    ): MeasureResult {
        WorkCounter.running?.measured(name)
        val placeable = measurable.measure(constraints)
        return layout(placeable.width, placeable.height) {
            WorkCounter.running?.placed(name)
            placeable.place(0, 0)
        }
    }

    override fun IntrinsicMeasureScope.minIntrinsicWidth(
        measurable: IntrinsicMeasurable,
        height: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name)
        return measurable.minIntrinsicWidth(height)
    }

    override fun IntrinsicMeasureScope.maxIntrinsicWidth(
        measurable: IntrinsicMeasurable,
        height: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name)
        return measurable.maxIntrinsicWidth(height)
    }

    override fun IntrinsicMeasureScope.minIntrinsicHeight(
        measurable: IntrinsicMeasurable,
        width: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name)
        return measurable.minIntrinsicHeight(width)
    }

    override fun IntrinsicMeasureScope.maxIntrinsicHeight(
        measurable: IntrinsicMeasurable,
        width: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name)
        return measurable.maxIntrinsicHeight(width)
    }
}
