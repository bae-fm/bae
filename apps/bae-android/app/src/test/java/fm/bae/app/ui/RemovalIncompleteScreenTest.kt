package fm.bae.app.ui

import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.activity.RemovalIncompleteScreen
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The screen offers no Retry for a failure that a second attempt can't fix, which no test can make core report. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = Application::class)
class RemovalIncompleteScreenTest {
    @get:Rule
    val compose = createAndroidComposeRule<ComponentActivity>()

    @Test
    fun aFailureRetryCannotPassOffersNoRetry() {
        val damaged = DisplayError("Something went wrong with the database.", "damaged", offersRetry = false)
        compose.setContent {
            TestTheme { RemovalIncompleteScreen(error = damaged, canRetry = false, onRetry = {}) }
        }

        compose.onAllNodesWithText(compose.activity.getString(R.string.retry)).assertCountEquals(0)
        compose.onAllNodesWithText(compose.activity.getString(R.string.reset_device)).assertCountEquals(0)
    }
}
