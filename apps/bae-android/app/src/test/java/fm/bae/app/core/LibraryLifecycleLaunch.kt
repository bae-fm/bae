package fm.bae.app.core

import androidx.compose.ui.test.isRoot
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.printToString
import fm.bae.app.HANG_GUARD_MS
import org.junit.Assert.fail

/** Waits until a node shows [text] in its text. */
internal fun ComposeTestRule.waitUntilShown(text: String) {
    waitUntil(HANG_GUARD_MS) { onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty() }
}

/** Fails, with the screen's semantics tree, unless a node shows [text] in its text. */
internal fun ComposeTestRule.requireShown(text: String) {
    if (onAllNodesWithText(text).fetchSemanticsNodes().isEmpty()) {
        fail("the screen does not show \"$text\":\n${onAllNodes(isRoot()).printToString(Int.MAX_VALUE)}")
    }
}

/** The person opens the Libraries screen from the library screen's ⋮ menu. */
internal fun ComposeTestRule.openLibraries() {
    onNodeWithContentDescription("More options").performClick()
    waitForIdle()
    onNodeWithText("Libraries").performClick()
    waitForIdle()
}

/** The person chooses Remove… on the open library's row of the Libraries screen, which closes it and asks on the welcome. */
internal fun ComposeTestRule.chooseRemoveOnOpenLibrary() {
    onAllNodesWithContentDescription("More")[0].performClick()
    waitForIdle()
    onNodeWithText("Remove…").performClick()
}

/** The person opens the ⋮ menu of the Libraries screen's second row, the library that is not open, and chooses [item]. */
internal fun ComposeTestRule.chooseOnOtherLibrary(item: String) {
    onAllNodesWithContentDescription("More")[1].performClick()
    waitForIdle()
    onNodeWithText(item).performClick()
}

/** The text of the question the welcome asks before it removes a library. */
internal const val REMOVE_ASK = "from this device?"

/** The person leaves the open library from the Libraries screen and cancels the welcome's question, which leaves the welcome. */
internal fun ComposeTestRule.reachWelcome() {
    openLibraries()
    chooseRemoveOnOpenLibrary()
    waitForIdle()
    onNodeWithText("Cancel").performClick()
    waitForIdle()
}

/** The heading of the welcome's list of libraries, which the welcome shows only while the device has one. */
internal const val LIBRARIES_LISTED = "Your libraries"
