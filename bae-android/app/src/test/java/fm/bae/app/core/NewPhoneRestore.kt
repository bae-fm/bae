package fm.bae.app.core

import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performTextInput
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY

/** The person of a new phone types [code] into the Enter code dialog, and waits for the app to settle. */
internal fun ComposeTestRule.typeCode(code: String) {
    waitUntilShown("Enter code")
    onNodeWithText("Enter code").performClick()
    onAllNodes(hasSetTextAction())[0].performTextInput(code)
    waitForIdle()
}

/** The person of a new phone types the restore code of an S3 library, and the welcome asks for the storage's key. */
internal fun ComposeTestRule.reachS3KeyDialog(code: String) {
    typeCode(code)
    onNodeWithText("Continue").performClick()
    waitForIdle()
    requireShown("Enter your credentials for your S3 storage.")
}

/** The person types the test library's S3 key into the key dialog's two fields, and waits for the app to settle. */
internal fun ComposeTestRule.typeS3Key() {
    onAllNodes(hasSetTextAction())[0].performTextInput(TEST_ACCESS_KEY)
    onAllNodes(hasSetTextAction())[1].performTextInput(TEST_SECRET_KEY)
    waitForIdle()
}

/** The person of a new phone types [invite], and the welcome asks for their name to join [library]. */
internal fun ComposeTestRule.reachJoinName(
    invite: String,
    library: String,
) {
    typeCode(invite)
    onNodeWithText("Continue").performClick()
    waitUntilShown("You are invited to $library")
    waitForIdle()
}

/** The person types [name] and taps Join, and the phone waits for the inviting device's answer. */
internal fun ComposeTestRule.joinAs(name: String) {
    onAllNodes(hasSetTextAction())[0].performTextInput(name)
    waitForIdle()
    onNodeWithText("Join").performClick()
    waitUntilShown("Waiting for Other Person to let you in…")
}
