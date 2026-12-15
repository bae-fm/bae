package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreAnswered
import fm.bae.app.NewPhoneTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person of a new phone enters the S3 key of a restore code and taps Add, and the phone joins the person's library. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = NewPhoneTestApp::class, qualifiers = "w411dp-h914dp")
class RestoreCodeAddedTest {
    @get:Rule
    val folder = TemporaryFolder()

    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryOpensOnThisPhone() {
        val app = compose.activity.application as NewPhoneTestApp
        compose.registerIdlingResource(CoreAnswered(checkNotNull(app.coreWaits)))
        OtherDevice(app.diagnostics, folder).use { other ->
            val library = other.libraryName()
            compose.reachS3KeyDialog(other.restoreCode())
            compose.typeS3Key()

            val counter =
                compose.counting {
                    compose.onNodeWithText("Add").performClick()
                    compose.waitUntilShown("No albums yet")
                }

            compose.openLibraries()
            compose.requireShown(library)
            assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.ADD_DEVICE_WITH_RESTORE_CODE, counter))
        }
    }
}
