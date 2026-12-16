package fm.bae.app.ui.onboarding

import android.app.Application
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.semantics.ProgressBarRangeInfo
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsNotEnabled
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasProgressBarRangeInfo
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isDialog
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.CoreWaits
import fm.bae.app.FakeAnswered
import fm.bae.app.NoErrorDisplays
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.FakeBridgeCancellation
import fm.bae.app.fakecore.owing
import fm.bae.app.ui.TestTheme
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeHostInterface

/** The welcome lists the codes saved on this phone: a tap restores one, and its menu's Delete… asks first. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class SavedCodesSectionTest {
    @get:Rule
    val compose = createComposeRule()

    private val answers = AnswerLine()

    @After
    fun releaseAnswers() = answers.release()

    private fun showWelcome(host: SavedCodesHost) {
        val bridge = answers.owing(BridgeHostInterface::class.java, host)
        compose.registerIdlingResource(FakeAnswered(answers, CoreWaits()))
        compose.setContent {
            val context = LocalContext.current
            val scope = rememberCoroutineScope()
            val flow =
                remember {
                    OnboardingFlow(
                        scope,
                        context,
                        OnboardingCore(
                            bridge,
                            NoErrorDisplays::display,
                            ::FakeBridgeCancellation,
                            ::unfakedOpenProgress,
                            ::fakeSetupStatus,
                        ),
                        null,
                        null,
                    ) {}
                }
            TestTheme { OnboardingSteps(flow) }
        }
    }

    /** Opens the only row's ⋮ menu and chooses Delete…. */
    private fun chooseDelete() {
        compose.onNodeWithContentDescription("More").performScrollTo().performClick()
        compose.onNodeWithText("Delete…").performClick()
    }

    @Test
    fun theWelcomeListsEachSavedLibraryWhereItIsStoredAndEntriesBaeCantRead() {
        showWelcome(SavedCodesHost(listOf(dropboxCode), unreadable = listOf(UNREADABLE_LIBRARY)))

        compose.onNodeWithText("Home Library").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Dropbox · ana@example.com").performScrollTo().assertIsDisplayed()
        compose.onNodeWithText("Restore code cannot be used").performScrollTo().assertIsDisplayed()
        compose
            .onNodeWithText("Saved in a format bae cannot read · $UNREADABLE_LIBRARY")
            .performScrollTo()
            .assertIsDisplayed()
        compose.onNodeWithText("Scan code").assertIsDisplayed()
    }

    @Test
    fun aPhoneWithNoSavedCodesShowsOnlyScanAndEnter() {
        showWelcome(SavedCodesHost(emptyList()))

        compose.onNodeWithText("Scan code").assertIsDisplayed()
        compose.onNodeWithText("SAVED ON THIS DEVICE").assertDoesNotExist()
    }

    /** Deleting is a local Block Store call, so its button only disables while it runs: no spinner stands in for it. */
    @Test
    fun aRunningDeleteDisablesDeleteWithNoSpinner() {
        val host = SavedCodesHost(listOf(dropboxCode))
        answers.hold("forgetSavedRestoreCode")
        showWelcome(host)

        chooseDelete()
        compose.onNode(hasText("Delete") and hasAnyAncestor(isDialog())).performClick()

        compose.onNodeWithContentDescription("More").assertIsDisplayed().assertIsNotEnabled()
        compose.onNode(hasProgressBarRangeInfo(ProgressBarRangeInfo.Indeterminate)).assertDoesNotExist()

        assertTrue(answers.handOnHeld("forgetSavedRestoreCode"))
        compose.waitForIdle()
        assertEquals(listOf("saved-dropbox"), host.forgotten)
        compose.onNodeWithText("Home Library").assertDoesNotExist()
    }
}
