package fm.bae.app.shots

import android.view.View
import androidx.compose.ui.test.junit4.ComposeContentTestRule
import androidx.compose.ui.test.onRoot
import builds.shots.ElementList
import builds.shots.ReadingOrder
import org.json.JSONObject

/** The elements that the element list of the drawn screen holds, with each node's children in [reading] order. */
internal fun ComposeContentTestRule.listedElements(reading: ReadingOrder): List<JSONObject> {
    val elements =
        ElementList
            .of(
                "android.test.listed",
                onRoot().fetchSemanticsNode(),
                embedded = emptyList(),
                unmerged = onRoot(useUnmergedTree = true).fetchSemanticsNode(),
                reading = reading,
            ).getJSONArray("elements")
    return (0 until elements.length()).map(elements::getJSONObject)
}

/** The labels of the drawn screen's elements in the order TalkBack reads them. [ReadingOrder.of] takes [screenOrder]. */
internal fun ComposeContentTestRule.labelsInReadingOrder(screenOrder: ReadingOrder?): List<String> {
    val window = onRoot().fetchSemanticsNode().root as View
    return listedElements(ReadingOrder.of(window, screenOrder))
        .filterNot { it.isNull("label") }
        .map { it.getString("label") }
}
