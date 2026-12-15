package fm.bae.app.ui.work

import android.view.View
import android.view.ViewParent
import android.view.WindowManager
import androidx.compose.ui.Modifier
import androidx.compose.ui.layout.IntrinsicMeasurable
import androidx.compose.ui.layout.IntrinsicMeasureScope
import androidx.compose.ui.layout.LayoutCoordinates
import androidx.compose.ui.layout.Measurable
import androidx.compose.ui.layout.MeasureResult
import androidx.compose.ui.layout.MeasureScope
import androidx.compose.ui.layout.onGloballyPositioned
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.node.CompositionLocalConsumerModifierNode
import androidx.compose.ui.node.LayoutModifierNode
import androidx.compose.ui.node.ModifierNodeElement
import androidx.compose.ui.node.currentValueOf
import androidx.compose.ui.platform.InspectorInfo
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.window.DialogWindowProvider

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

/** Counts a measure of [view] under its class's name, in the counter that runs. */
fun countsViewMeasure(view: View) {
    val counter = WorkCounter.running ?: return
    counter.measured(view.javaClass.simpleName, view)
    if (view.isInDialog()) counter.inDialog(view.javaClass.simpleName, view)
}

/** Counts a layout of [view] under its class's name, in the counter that runs. */
fun countsViewLayout(view: View) {
    WorkCounter.running?.placed(view.javaClass.simpleName, view)
}

/**
 * Whether this view is in a dialog's window, which sizes itself to what it shows, so Android measures that more than
 * once in a frame. A sheet's window fills the screen and is no such window.
 */
private fun View.isInDialog(): Boolean =
    generateSequence(this as? ViewParent ?: parent) { it.parent }
        .filterIsInstance<DialogWindowProvider>()
        .any { it.window.attributes.height == WindowManager.LayoutParams.WRAP_CONTENT }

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
    LayoutModifierNode,
    CompositionLocalConsumerModifierNode {
    override fun MeasureScope.measure(
        measurable: Measurable,
        constraints: Constraints,
    ): MeasureResult {
        WorkCounter.running?.let { counter ->
            counter.measured(name, this@CountsLayoutNode)
            if (currentValueOf(LocalView).isInDialog()) counter.inDialog(name, this@CountsLayoutNode)
        }
        val placeable = measurable.measure(constraints)
        return layout(placeable.width, placeable.height) {
            WorkCounter.running?.placed(name, this@CountsLayoutNode)
            placeable.place(0, 0)
        }
    }

    override fun IntrinsicMeasureScope.minIntrinsicWidth(
        measurable: IntrinsicMeasurable,
        height: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name, this@CountsLayoutNode)
        return measurable.minIntrinsicWidth(height)
    }

    override fun IntrinsicMeasureScope.maxIntrinsicWidth(
        measurable: IntrinsicMeasurable,
        height: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name, this@CountsLayoutNode)
        return measurable.maxIntrinsicWidth(height)
    }

    override fun IntrinsicMeasureScope.minIntrinsicHeight(
        measurable: IntrinsicMeasurable,
        width: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name, this@CountsLayoutNode)
        return measurable.minIntrinsicHeight(width)
    }

    override fun IntrinsicMeasureScope.maxIntrinsicHeight(
        measurable: IntrinsicMeasurable,
        width: Int,
    ): Int {
        WorkCounter.running?.askedIntrinsic(name, this@CountsLayoutNode)
        return measurable.maxIntrinsicHeight(width)
    }
}
