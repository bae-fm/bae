package fm.bae.app.ui.library

import android.app.Application
import androidx.compose.ui.test.junit4.v2.createComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.data.LiveQueryState
import fm.bae.app.ui.TestTheme
import fm.bae.app.ui.components.AndroidDialog
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge.BridgeKeptName
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class PersonMergeDialogTest {
    @get:Rule
    val compose = createComposeRule()

    @Test
    fun aRetryablePreviewFailureRunsRetry() {
        var retries = 0
        compose.setContent {
            TestTheme {
                AndroidDialog(
                    onDismissRequest = {},
                    parts =
                        personMergeParts(
                            personName = "Mara Quill",
                            otherName = "Mara Quil",
                            read = LiveQueryState.Failed(BridgeException.Diagnostic(BridgeErrorCategory.Network, "offline")),
                            onRetry = { retries++ },
                            kept = BridgeKeptName.THIS,
                            onKeep = {},
                            onMerge = {},
                            onDismiss = {},
                        ),
                )
            }
        }
        compose.onNodeWithText("Retry").performClick()
        assertEquals(1, retries)
    }
}
