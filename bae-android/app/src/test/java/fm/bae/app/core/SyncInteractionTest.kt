package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsEnabled
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TEST_ACCESS_KEY
import fm.bae.app.TEST_SECRET_KEY
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Sync page, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SyncInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openSync() {
        compose.openLibrarySettings()
        compose.clickText("Sync")
        compose.waitForText("Restore code")
    }

    @Test
    fun showRevealsTheRestoreCode() {
        openSync()
        compose.onNodeWithContentDescription("Restore code, partly hidden").assertIsDisplayed()

        val counter = compose.counting { compose.clickText("Show code") }

        compose.onNodeWithText("Hide").assertIsDisplayed()
        assertWithinBudget(Interaction.SHOW_RESTORE_CODE, counter)
    }

    @Test
    fun hideMasksTheRestoreCodeAgain() {
        openSync()
        compose.clickText("Show code")

        val counter = compose.counting { compose.clickText("Hide") }

        compose.onNodeWithContentDescription("Restore code, partly hidden").assertIsDisplayed()
        assertWithinBudget(Interaction.HIDE_RESTORE_CODE, counter)
    }

    @Test
    fun replaceKeyOpensTheKeyDialog() {
        openSync()
        compose.onNodeWithText(TEST_ACCESS_KEY).assertIsDisplayed()

        val counter = compose.counting { compose.clickText("Replace key") }

        compose.onNodeWithText("Enter a key that can use this library’s S3 storage.").assertIsDisplayed()
        compose.onNodeWithText("Save").assertIsNotEnabled()
        assertWithinBudget(Interaction.OPEN_S3_KEY_REPLACEMENT, counter)
    }

    @Test
    fun cancelClosesTheKeyDialog() {
        openSync()
        compose.clickText("Replace key")

        val counter = compose.counting { compose.clickText("Cancel") }

        compose.onNodeWithText("Enter a key that can use this library’s S3 storage.").assertDoesNotExist()
        assertWithinBudget(Interaction.CANCEL_S3_KEY_REPLACEMENT, counter)
    }

    @Test
    fun saveUsesTheNewKey() {
        openSync()
        compose.clickText("Replace key")
        compose.onNode(hasSetTextAction() and hasText("Access key ID")).performTextInput(TEST_ACCESS_KEY)
        compose.onNode(hasSetTextAction() and hasText("Secret access key")).performTextInput(TEST_SECRET_KEY)
        compose.waitForIdle()
        compose.onNodeWithText("Save").assertIsEnabled()

        val counter =
            compose.counting {
                compose.clickText("Save")
                compose.waitForText("Saved the new S3 key.")
                // Saving the key starts a sync pass, whose changes reach the screen.
                compose.awaitSync()
            }

        compose.onNodeWithText("Enter a key that can use this library’s S3 storage.").assertDoesNotExist()
        assertWithinBudget(Interaction.SAVE_S3_KEY, counter)
    }

    @Test
    fun dismissRemovesTheSavedKeyLine() {
        openSync()
        compose.clickText("Replace key")
        compose.onNode(hasSetTextAction() and hasText("Access key ID")).performTextInput(TEST_ACCESS_KEY)
        compose.onNode(hasSetTextAction() and hasText("Secret access key")).performTextInput(TEST_SECRET_KEY)
        compose.clickText("Save")
        compose.waitForText("Saved the new S3 key.")
        compose.awaitSync()
        compose.onNodeWithContentDescription("Dismiss").performScrollTo()
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithContentDescription("Dismiss").performClick() }

        compose.onNodeWithText("Saved the new S3 key.").assertDoesNotExist()
        assertWithinBudget(Interaction.DISMISS_S3_KEY_LINE, counter)
    }
}
