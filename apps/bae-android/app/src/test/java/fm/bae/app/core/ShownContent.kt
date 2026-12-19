package fm.bae.app.core

import android.app.Activity
import android.view.View
import android.view.ViewGroup
import androidx.compose.ui.node.RootForTest
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getAllSemanticsNodes
import androidx.compose.ui.semantics.getOrNull

/**
 * The words, descriptions and progress indicators that [activity]'s window shows, read without waiting for the app,
 * so a wait for the app to settle can call it. A sheet or a dialog has a window of its own and adds nothing.
 */
internal fun shownContent(activity: Activity): List<String> =
    rootsUnder(activity.window.decorView).flatMap { root ->
        root.semanticsOwner.getAllSemanticsNodes(mergingEnabled = false).flatMap { node ->
            val config = node.config
            buildList {
                config.getOrNull(SemanticsProperties.Text)?.forEach { add(it.text) }
                config.getOrNull(SemanticsProperties.EditableText)?.let { add(it.text) }
                config.getOrNull(SemanticsProperties.ContentDescription)?.let { addAll(it) }
                config.getOrNull(SemanticsProperties.StateDescription)?.let { add(it) }
                config.getOrNull(SemanticsProperties.ProgressBarRangeInfo)?.let { add("progress ${it.current}") }
                config.getOrNull(SemanticsProperties.ToggleableState)?.let { add("toggle $it") }
                config.getOrNull(SemanticsProperties.Selected)?.let { add("selected $it") }
            }
        }
    }

private fun rootsUnder(view: View): List<RootForTest> =
    when (view) {
        is RootForTest -> listOf(view)
        is ViewGroup -> (0 until view.childCount).flatMap { rootsUnder(view.getChildAt(it)) }
        else -> emptyList()
    }
