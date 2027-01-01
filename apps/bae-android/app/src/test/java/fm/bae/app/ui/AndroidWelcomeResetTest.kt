package fm.bae.app.ui

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.FailedStep
import fm.bae.app.PreparedReset
import fm.bae.app.R
import fm.bae.app.ScreenFailure
import fm.bae.app.activity.AndroidWelcomeReset
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeDeviceReset
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge.bridgeRecoveryLines
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeStoredAt
import uniffi.bae_bridge_shared.bridgeResetWords
import uniffi.bae_bridge_sync.BridgeSyncRetryOutcome

/** A reset whose preparation fails shows the failure on the screen that offered it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidWelcomeResetTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    /**
     * Preparing the reset reads this device's state and can throw; the tap must not escape. The failure shows as a
     * failed reset does: the step's title and Retry, with the error's line behind Details.
     */
    @Test
    fun aFailedPreparationShowsAsAFailedResetWithRetry() {
        val calls = mutableListOf<String>()
        val why =
            ScreenFailure(
                FailedStep.LibraryOpen("home"),
                DisplayError("This device cannot sync.", "another copy of this device"),
            )
        compose.setContent {
            TestTheme {
                AndroidWelcomeReset(
                    libraryId = "home",
                    words = bridgeResetWords(BridgeStoredAt.Cloud),
                    error = why,
                    lines = bridgeRecoveryLines(),
                    prepare = { throw BridgeException.Diagnostic(BridgeErrorCategory.Internal, "device name unreadable") },
                    errors = TestErrorDisplays,
                    onReset = { _, _ -> calls += "reset" },
                    onSignIn = { _, _ -> calls += "sign in" },
                    onLeave = { calls += "leave" },
                )
            }
        }

        compose.onNodeWithText("Reset from cloud…").performClick()
        compose.waitForIdle()

        compose.onNodeWithText("Could not reset from cloud").assertIsDisplayed()
        compose.onNodeWithText(compose.activity.getString(R.string.retry)).assertIsDisplayed()
        assertEquals(emptyList<String>(), calls)

        compose.onNodeWithText(compose.activity.getString(R.string.details)).performClick()
        compose.onNodeWithText("Couldn't prepare the reset.", substring = true).assertIsDisplayed()
    }

    private data object TestErrorDisplays : ErrorDisplays {
        override fun display(reason: BridgePlaybackErrorReason): DisplayError = error("no playback failure shows here")

        override fun display(error: BridgeException) = DisplayError("Couldn't prepare the reset.", "device name unreadable")

        override fun display(outcome: BridgeSyncRetryOutcome): DisplayError? = null

        override fun display(outcome: BridgePlayOutcome): DisplayError? = null
    }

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
                    prepare = { PreparedReset(BridgeDeviceReset(NoHandle), mac, words, bridgeRecoveryLines().resetWarning) },
                    errors = TestErrorDisplays,
                    onReset = { _, _ -> },
                    onSignIn = { _, _ -> },
                    onLeave = {},
                )
            }
        }

        compose.onNodeWithText("Reset from Ana’s Mac…").performClick()
        compose.waitForIdle()

        compose.onNodeWithText("Reset from Ana’s Mac?").assertExists()
    }
}
