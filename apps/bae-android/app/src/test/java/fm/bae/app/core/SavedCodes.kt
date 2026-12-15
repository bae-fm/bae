package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick

/** The heading of the welcome's list of restore codes saved on the phone. */
internal const val SAVED_CODES_LISTED = "Saved on this device"

/** The row of the saved restore code, which restores its library when tapped. */
internal fun ComposeTestRule.savedCodeRow(): SemanticsNodeInteraction =
    onNode(SemanticsMatcher("taps to restore") { it.config.getOrNull(SemanticsActions.OnClick)?.label == "Restore" })

/** The person leaves the open library and confirms its removal: the welcome lists its saved restore code. */
internal fun ComposeTestRule.reachSavedCode() {
    reachEmptyWelcome()
    requireShown(SAVED_CODES_LISTED)
}

/** The person chooses Delete… in the saved code's ⋮ menu, and waits for the app to settle. */
internal fun ComposeTestRule.chooseDeleteSavedCode() {
    onNodeWithContentDescription("More").performClick()
    waitForIdle()
    onNodeWithText("Delete…").performClick()
    waitForIdle()
}
