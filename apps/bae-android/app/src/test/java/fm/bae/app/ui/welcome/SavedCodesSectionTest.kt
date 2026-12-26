package fm.bae.app.ui.welcome

import android.app.Application
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BugReports
import fm.bae.app.FakeAnswered
import fm.bae.app.NoErrorDisplays
import fm.bae.app.fakecore.AnswerLine
import fm.bae.app.fakecore.FakeBridgeCancellation
import fm.bae.app.fakecore.owing
import fm.bae.app.ui.TestTheme
import org.junit.After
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
        compose.registerIdlingResource(FakeAnswered(answers))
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
                            BugReports(),
                            ::fakeSetupStatus,
                            RestoreCore(::FakeBridgeCancellation, ::unfakedOpenProgress),
                        ),
                        null,
                        null,
                    ) {}
                }
            TestTheme { OnboardingSteps(flow) }
        }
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
}
