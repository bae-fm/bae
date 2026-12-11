package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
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
}
