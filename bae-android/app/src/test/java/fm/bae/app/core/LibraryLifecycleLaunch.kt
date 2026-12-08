package fm.bae.app.core

import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.printToString
import fm.bae.app.AppSessionHolder
import fm.bae.app.BaeTestApp
import fm.bae.app.CoreAnswered
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.ui.work.WorkCounter
import kotlinx.coroutines.runBlocking
import org.junit.Assert.fail
import uniffi.bae_bridge.BridgeLibrarySetup

/**
 * Waits until the app has opened the run's library and shows [shown], which the app does on its own threads before
 * the app counts any wait, then until the app settles.
 */
internal fun ComposeTestRule.launched(
    app: BaeTestApp,
    shown: String = TWELVE_DISC_ALBUM,
) {
    registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
    waitUntilShown(shown)
    waitForIdle()
}

/** Waits until a node shows [text] in its text. */
internal fun ComposeTestRule.waitUntilShown(
    text: String,
    substring: Boolean = false,
) {
    waitUntil(HANG_GUARD_MS) { onAllNodesWithText(text, substring = substring).fetchSemanticsNodes().isNotEmpty() }
}

/** Waits until no node shows [text] in its text. */
internal fun ComposeTestRule.waitUntilGone(
    text: String,
    substring: Boolean = false,
) {
    waitUntil(HANG_GUARD_MS) { onAllNodesWithText(text, substring = substring).fetchSemanticsNodes().isEmpty() }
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
internal fun ComposeTestRule.requireShown(
    text: String,
    substring: Boolean = false,
) {
    if (onAllNodesWithText(text, substring = substring).fetchSemanticsNodes().isEmpty()) {
        fail("the screen does not show \"$text\":\n${onRoot().printToString(Int.MAX_VALUE)}")
    }
}

/** Adds a library named [name] to this device beside the open one, and lists the device's libraries again. */
internal fun BaeTestApp.addLibrary(name: String) {
    runBlocking {
        host.createLibrary(name, "UI Test", "UI Test Phone", BridgeLibrarySetup(host)).close()
        AppSessionHolder.reloadLibraries(this@addLibrary)
    }
}

/** The person opens the Libraries screen from the library screen's ⋮ menu. */
internal fun ComposeTestRule.openLibraries() {
    onNodeWithContentDescription("More options").performClick()
    waitForIdle()
    onNodeWithText("Libraries").performClick()
    waitUntilShown("Libraries")
    waitForIdle()
}

/** The person chooses Remove… on the open library's row of the Libraries screen, which closes it and asks on the welcome. */
internal fun ComposeTestRule.chooseRemoveOnOpenLibrary() {
    onAllNodesWithContentDescription("More")[0].performClick()
    waitForIdle()
    onNodeWithText("Remove…").performClick()
}

/** The text of the question the welcome asks before it removes a library. */
internal const val REMOVE_ASK = "from this device?"

/** The person leaves the open library from the Libraries screen and cancels the welcome's question, which leaves the welcome. */
internal fun ComposeTestRule.reachWelcome() {
    openLibraries()
    chooseRemoveOnOpenLibrary()
    waitUntilShown(REMOVE_ASK, substring = true)
    waitForIdle()
    onNodeWithText("Cancel").performClick()
    waitUntilGone(REMOVE_ASK, substring = true)
    waitUntilShown("Add library")
    waitForIdle()
}

/** The heading of the welcome's list of libraries, which the welcome shows only while the device has one. */
internal const val LIBRARIES_LISTED = "Your libraries"
