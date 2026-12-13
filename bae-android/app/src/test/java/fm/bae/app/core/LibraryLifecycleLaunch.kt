package fm.bae.app.core

import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.printToString
import fm.bae.app.BaeTestApp
import fm.bae.app.CoreAnswered
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.ui.work.WorkCounter
import org.junit.Assert.fail

/**
 * Waits until the app has opened the run's library and shows its [album], which the app does on its own threads before
 * the app counts any wait, then until the library has synced and the app settles. Returns the wait for core it
 * registers, which a test that looks at the screen while an answer is held takes off and puts back.
 */
internal fun ComposeTestRule.launched(
    app: BaeTestApp,
    album: String = TWELVE_DISC_ALBUM,
): CoreAnswered {
    val answered = CoreAnswered(checkNotNull(app.coreWaits))
    registerIdlingResource(answered)
    waitUntilShown(album)
    awaitSync()
    return answered
}

/** Waits until a node shows [text] in its text. */
internal fun ComposeTestRule.waitUntilShown(text: String) {
    waitUntil(HANG_GUARD_MS) { onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty() }
}

/** Runs [interaction] and the wait for the app to settle, and returns the work the app did meanwhile. */
internal fun ComposeTestRule.counting(interaction: () -> Unit): WorkCounter {
    val counter = WorkCounter.start { mainClock.currentTime }
    try {
        interaction()
        waitForIdle()
    } finally {
        WorkCounter.stop()
    }
    return counter
}

/** Fails, with the screen's semantics tree, unless a node shows [text] in its text. */
internal fun ComposeTestRule.requireShown(text: String) {
    if (onAllNodesWithText(text).fetchSemanticsNodes().isEmpty()) {
        fail("the screen does not show \"$text\":\n${onRoot().printToString(Int.MAX_VALUE)}")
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

/** The person leaves the open library from the Libraries screen and confirms the removal, which leaves the welcome with no library. */
internal fun ComposeTestRule.reachEmptyWelcome() {
    openLibraries()
    chooseRemoveOnOpenLibrary()
    waitForIdle()
    onNodeWithText("Remove").performClick()
    waitForIdle()
}

/** The heading of the welcome's list of libraries, which the welcome shows only while the device has one. */
internal const val LIBRARIES_LISTED = "Your libraries"
