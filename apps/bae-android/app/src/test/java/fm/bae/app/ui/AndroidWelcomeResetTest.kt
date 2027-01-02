package fm.bae.app.ui

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.FailedStep
import fm.bae.app.ScreenFailure
import fm.bae.app.activity.AndroidWelcomeReset
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.bridgeRecoveryLines
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.bridgeResetWords

/** The screen that offers a reset and asks before it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidWelcomeResetTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    /** A failed open of a library that a computer keeps offers the reset by the computer's name. */
    @Test
    fun theOfferAndItsQuestionNameTheComputer() {
        val mac = BridgeStoredAt.Computer("Ana’s Mac")
        val words = bridgeResetWords(mac)
        compose.setContent {
            TestTheme {
                AndroidWelcomeReset(
                    libraryId = "home",
                    words = words,
                    error = ScreenFailure(FailedStep.LibraryOpen("home"), DisplayError("Something went wrong.", "damaged")),
                    lines = bridgeRecoveryLines(),
                    onReset = {},
                    onSignIn = {},
                    onLeave = {},
                )
            }
        }

        compose.onNodeWithText("Reset from Ana’s Mac…").performClick()
        compose.waitForIdle()

        compose.onNodeWithText("Reset from Ana’s Mac?").assertExists()
    }
}
