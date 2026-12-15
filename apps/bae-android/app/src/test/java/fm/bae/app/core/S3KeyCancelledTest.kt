package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.NewPhoneTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person of a new phone cancels the S3 key dialog, and the welcome goes back to its code buttons. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class S3KeyCancelledTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeGoesBackToItsCodeButtons() {
        val app = compose.activity.application as NewPhoneTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        OtherDevice(app.diagnostics, folder).use { other ->
            compose.reachS3KeyDialog(other.restoreCode())

            val counter = compose.counting { compose.onNodeWithText("Cancel").performClick() }

            compose.requireShown("Enter code")
            compose.requireShown("Scan code")
            assertTrue(compose.onAllNodesWithText("Enter your credentials for your S3 storage.").fetchSemanticsNodes().isEmpty())
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.CANCEL_S3_KEY, counter))
        }
    }
}
