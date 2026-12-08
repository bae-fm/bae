package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person taps another library on the Libraries screen, and it opens in place of the open one. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class LibrarySwitchedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theOtherLibraryOpens() {
        val app = compose.activity.application as BaeTestApp
        compose.launched(app)
        app.addLibrary("Second Library")
        compose.openLibraries()
        compose.waitUntilShown("Second Library")
        compose.waitForIdle()

        // The app opens the library on its own threads, which the app's waits do not count, so the interaction ends
        // when the first library's album has left the screen.
        val counter =
            compose.counting {
                compose.onNodeWithText("Second Library").performClick()
                compose.waitUntilGone(TWELVE_DISC_ALBUM)
            }

        compose.onNodeWithContentDescription("More options").assertIsDisplayed()
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.SWITCH_LIBRARY, counter))
    }
}
