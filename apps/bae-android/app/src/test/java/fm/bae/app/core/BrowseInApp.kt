package fm.bae.app.core

import android.os.Looper
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasContentDescription
import androidx.compose.ui.test.hasScrollToIndexAction
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeTestApp
import fm.bae.app.NEWEST_ALBUM
import fm.bae.app.data.SEARCH_DEBOUNCE_MS
import org.junit.Assert.assertTrue
import org.robolectric.Shadows.shadowOf
import uniffi.bae_bridge.BridgeList
import java.time.Duration

/** Waits until the app has opened [fm.bae.app.BrowseTestApp]'s library and shows its newest album, then settles. */
internal fun InAppRule.startOnTheBrowser() = launched(activity.application as BaeTestApp, NEWEST_ALBUM)

/** Chooses [item] in the menu of the views, under the heading that names the view [current]. */
internal fun InAppRule.chooseView(
    current: String,
    item: String,
) {
    clickText(current)
    clickText(item)
}

/** Chooses [item] in the library's ⋮ menu. */
internal fun InAppRule.chooseInMoreMenu(item: String) {
    onNodeWithContentDescription("More options").performClick()
    waitForIdle()
    clickText(item)
}

/** Opens search from the library's header. */
internal fun InAppRule.openSearch() {
    onNodeWithContentDescription("Search").performClick()
    waitForIdle()
}

/** Types [text] in the search field and pauses, as long as the search waits before it asks core. */
internal fun InAppRule.typeInSearch(text: String) {
    onNode(hasSetTextAction()).performTextInput(text)
    waitForIdle()
    finishTypingPause()
    waitForIdle()
}

/** Lets the pause pass that a screen waits after a typed text before it asks core for what the text finds. */
internal fun finishTypingPause() {
    shadowOf(Looper.getMainLooper()).idleFor(Duration.ofMillis(SEARCH_DEBOUNCE_MS))
}

/** The library's grid or list, or search's results: the screen's one list that scrolls to an index. */
internal fun InAppRule.list() = onNode(hasScrollToIndexAction())

/** Fails unless a page is pushed over the library: its bar has a way back. */
internal fun InAppRule.assertOnAPage() {
    onNode(hasContentDescription("Back", substring = true)).assertIsDisplayed()
}

/** Waits until the now-playing bar names a track and offers to pause it, which it does once the track plays. */
internal fun InAppRule.waitUntilATrackPlays() {
    waitUntilShows(hasContentDescription("Now playing, ", substring = true))
    waitUntilShows(hasContentDescription("Pause"))
}

/** Waits until core's count of History's plays, which core sends again on each change, has a play. */
internal fun InAppRule.awaitTheRecordedPlay() =
    onLibrary("recording the play") { handle ->
        handle.subscribeListCount(BridgeList.History(null)).use { count ->
            do {
                val plays = count.next().rows
            } while (plays == 0uL)
        }
    }

/**
 * Waits until core has recorded the first play of the library's history (§5.3) and a sync pass after that write has
 * ended. Playback records a play on its own clock, once half the track has played, so a test that counts an
 * interaction while a track plays does this first: otherwise the values the write and its pass send the app would
 * arrive during the count in some runs only.
 */
internal fun InAppRule.awaitThePlaySynced() {
    awaitTheRecordedPlay()
    awaitSync()
}

/** Fails unless the node of [first] comes before the node of [second] in reading order: above it, or left of it. */
internal fun InAppRule.assertReadsBefore(
    first: String,
    second: String,
) {
    onNodeWithText(first).assertIsDisplayed()
    val a = onNodeWithText(first).fetchSemanticsNode().boundsInRoot
    val b = onNodeWithText(second).fetchSemanticsNode().boundsInRoot
    assertTrue("\"$first\" does not read before \"$second\": $a, $b", a.top < b.top || (a.top == b.top && a.left < b.left))
}
