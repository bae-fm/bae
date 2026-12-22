package fm.bae.app.ui.welcome

import android.app.Application
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasSetTextAction
import androidx.compose.ui.test.junit4.v2.createComposeRule
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.ui.TestTheme
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class AndroidWelcomeAddCodeS3KeyTest {
    @get:Rule
    val compose = createComposeRule()

    /** With the key ID already typed, the secret key is the field the person types in next, so it has the focus. */
    @Test
    fun theSecretKeyTakesTheFocusOnceTheIdIsTyped() {
        compose.setContent {
            TestTheme {
                AndroidWelcomeAddCodeS3Key(
                    text = RestoreText.of(CodeEntry.NewDevice),
                    keys = S3KeyInput(accessKeyId = "AKIA4EXAMPLE"),
                    error = null,
                    onRestore = {},
                    onBack = {},
                )
            }
        }

        // The dialog's fields, in order: the access key ID, then the secret key.
        compose.onAllNodes(hasSetTextAction())[1].assertIsFocused()
    }
}
