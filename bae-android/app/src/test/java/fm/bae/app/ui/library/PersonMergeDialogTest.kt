package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.data.LiveValue
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidDialog
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeKeptName

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class PersonMergeDialogTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aRetryablePreviewFailureShowsDetailsAndRetry() {
        compose.setContent {
            TestTheme {
                AndroidDialog(
                    onDismissRequest = {},
                    parts =
                        personMergeParts(
                            personName = "Mara Quill",
                            otherName = "Mara Quil",
                            read = { LiveValue.Failed(DisplayError("Could not read the preview.", "Database busy.")) },
                            onRetry = {},
                            kept = BridgeKeptName.THIS,
                            onKeep = {},
                            onMerge = {},
                            onDismiss = {},
                        ),
                )
            }
        }
        compose.onNodeWithText("Could not read the preview.").assertIsDisplayed()
        compose.onNodeWithText("Details").assertIsDisplayed()
        compose.onNodeWithText("Retry").assertIsDisplayed()
    }
}
