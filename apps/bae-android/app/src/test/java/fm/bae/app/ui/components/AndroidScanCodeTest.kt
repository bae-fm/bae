package fm.bae.app.ui.components

import android.app.Application
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Where no QR code can hold what a sheet would show, it says so in the code's place. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidScanCodeTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aCodeTooLongToDrawSaysSoAndStillOffersCopyCode() {
        compose.setContent {
            TestTheme {
                AndroidScanCode(
                    instruction = "Scan or enter the code on the new device.",
                    // Longer than the largest QR code holds.
                    qr = "a".repeat(4_000),
                    code = "PAIR-1234",
                )
            }
        }

        compose.onNodeWithText("bae could not draw the QR code. You can still copy the code.").assertIsDisplayed()
        compose.onNodeWithContentDescription("QR code").assertDoesNotExist()
        compose.onNodeWithText("Copy code").assertIsDisplayed()
    }
}
