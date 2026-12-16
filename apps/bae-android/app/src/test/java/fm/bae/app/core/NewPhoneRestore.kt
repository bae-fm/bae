package fm.bae.app.core

import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.ComposeTestRule
import androidx.compose.ui.test.performTextInput
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY
import uniffi.bae_bridge.BridgeS3Credentials

/** Types a code into the welcome's code dialog. */
internal fun InAppRule.typeCode(code: String) {
    clickText("Enter code")
    onNode(hasSetTextAction()).performTextInput(code)
    waitForIdle()
}

/** Types the restore code and opens the dialog for its S3 key. */
internal fun InAppRule.reachS3KeyDialog() {
    typeCode(RESTORE_CODE)
    clickText("Continue")
    requireShown("Enter your credentials for your S3 storage.")
}

internal val RESTORE_CREDENTIALS = BridgeS3Credentials(TEST_ACCESS_KEY, TEST_SECRET_KEY)

/** Types the fixture's S3 key into the dialog's two fields. */
internal fun ComposeTestRule.typeS3Key() {
    onAllNodes(hasSetTextAction())[0].performTextInput(TEST_ACCESS_KEY)
    onAllNodes(hasSetTextAction())[1].performTextInput(TEST_SECRET_KEY)
    waitForIdle()
}

/** Enters the invite and opens the form that asks for the person's name. */
internal fun InAppRule.reachJoinName() {
    typeCode(INVITE_CODE)
    clickText("Continue")
    requireShown("You are invited to $INVITED_LIBRARY")
}

/** Types the person's name before they join. */
internal fun InAppRule.typeJoinName() {
    onNode(hasSetTextAction()).performTextInput(JOINER)
    waitForIdle()
}
