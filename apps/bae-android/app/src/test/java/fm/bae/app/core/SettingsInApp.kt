@file:OptIn(androidx.compose.ui.test.ExperimentalTestApi::class)

package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.state.ToggleableState
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.AndroidComposeTestRule
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextReplacement
import androidx.test.ext.junit.rules.ActivityScenarioRule
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.activity.MainActivity
import fm.bae.app.fakecore.SettingsLibraryReads
import fm.bae.app.fakecore.SettingsPlayback
import fm.bae.app.ui.work.BudgetedInteraction
import fm.bae.app.ui.work.WorkBudgets
import fm.bae.app.ui.work.WorkCounter
import org.junit.Assert.assertEquals
import org.junit.Before

/** The compose rule of a test that opens the app's own activity. */
internal typealias InAppRule = AndroidComposeTestRule<ActivityScenarioRule<MainActivity>, MainActivity>

/** A settings interaction starts with the library open and the fake's first answers delivered. */
abstract class SettingsInteraction : InteractionOnFake() {
    internal val settings get() = handle.settings as SettingsLibraryReads
    internal val playback get() = handle.playback as SettingsPlayback

    @Before
    fun openSettingsLibrary() = openLibrary()
}

/** The person's back gesture, once the app has settled. */
internal fun InAppRule.goBack() {
    runOnUiThread { activity.onBackPressedDispatcher.onBackPressed() }
    waitForIdle()
}

/** Opens Settings from the person's menu in the library's header, and waits for the app to settle. */
internal fun InAppRule.openSettings() {
    onNodeWithContentDescription("Your menu").performClick()
    onNodeWithText("Settings").performClick()
    waitForIdle()
}

/** Clicks the row or button whose text is [text], and waits for the app to settle. */
internal fun InAppRule.clickText(text: String) {
    onNodeWithText(text).performClick()
    waitForIdle()
}

/** Opens More, chooses [item], and waits for the app to settle. */
internal fun ComposeTestRule.chooseFromMoreMenu(item: String) {
    onNodeWithContentDescription("More").performClick()
    waitForIdle()
    onNodeWithText(item).performClick()
    waitForIdle()
}

/** Waits until the screen shows [text], which core's answer brings. */
internal fun InAppRule.waitForText(text: String): SemanticsNodeInteraction {
    waitUntil(HANG_GUARD_MS) { onAllNodesWithText(text).fetchSemanticsNodes().isNotEmpty() }
    return onNodeWithText(text)
}

/** Waits until a node matches [matcher], as core's answer shows it. */
internal fun InAppRule.waitUntilShows(matcher: SemanticsMatcher) = waitUntilAtLeastOneExists(matcher, HANG_GUARD_MS)

/** Waits until no node matches [matcher], as core's answer takes it from the screen. */
internal fun InAppRule.waitUntilGone(matcher: SemanticsMatcher) = waitUntilDoesNotExist(matcher, HANG_GUARD_MS)

/**
 * Taps the switch row named [title] and waits until the row shows the other state, as core's answer or the device's
 * saved choice gives it; returns the state the row shows then.
 */
internal fun InAppRule.toggle(title: String): ToggleableState {
    val before = onNodeWithText(title).fetchSemanticsNode().config[SemanticsProperties.ToggleableState]
    val after = if (before == ToggleableState.On) ToggleableState.Off else ToggleableState.On
    clickText(title)
    onNodeWithText(title).assert(SemanticsMatcher.expectValue(SemanticsProperties.ToggleableState, after))
    return after
}

/** Runs [interaction] and waits until the app has settled, and returns what the app did meanwhile. */
internal fun InAppRule.counting(interaction: () -> Unit): WorkCounter {
    val counter = WorkCounter.start { mainClock.currentTime }
    try {
        interaction()
        waitForIdle()
    } finally {
        WorkCounter.stop()
    }
    return counter
}

/**
 * Fails with each composable and View class that did more work in [interaction] than its budget allows; checks nothing
 * for an interaction that counts no work ([Interaction.countsWork]).
 */
internal fun assertWithinBudget(
    interaction: BudgetedInteraction,
    counter: WorkCounter,
) {
    if (!interaction.countsWork) return
    assertEquals(emptyList<String>(), WorkBudgets.overBudget(interaction, counter))
}

/** Opens the Library page of Settings, and waits for the app to settle. */
internal fun InAppRule.openLibrarySettings() {
    openSettings()
    clickText("Library")
}

/** Opens People and devices from the Library page, and waits until it shows the people core read. */
internal fun InAppRule.openPeople() {
    openLibrarySettings()
    clickText("People and devices")
    waitForText("Devices")
}

/** Replaces the text of the dialog's one text field with [text]. */
internal fun InAppRule.replaceFieldText(text: String) {
    onNode(hasSetTextAction()).performTextReplacement(text)
    waitForIdle()
}
