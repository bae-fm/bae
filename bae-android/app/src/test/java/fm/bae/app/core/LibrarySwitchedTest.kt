package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.HANG_GUARD_MS
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person taps another library on the Libraries screen, and it opens in place of the open one. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class LibrarySwitchedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theOtherLibraryOpens() {
        val app = compose.activity.application as BaeTestApp
        compose.launched(app)
        compose.openLibraries()

        val counter =
            compose.counting {
                compose.onNodeWithText(SECOND_LIBRARY).performClick()
                // The open runs on the app's own threads before the app counts any wait, so the test waits for the
                // other library, which has no album. The idle wait in the condition hands core's answers on.
                compose.waitUntil(HANG_GUARD_MS) {
                    compose.waitForIdle()
                    compose.onAllNodesWithText("No albums yet").fetchSemanticsNodes().isNotEmpty()
                }
                compose.awaitSync()
            }

        compose.onAllNodesWithText(TWELVE_DISC_ALBUM).assertCountEquals(0)
        compose.onNodeWithContentDescription("More options").assertIsDisplayed()
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.SWITCH_LIBRARY, counter))
    }
}
