package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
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

        val counter = compose.counting { compose.onNodeWithText("Second Library").performClick() }

        compose.waitUntilGone(TWELVE_DISC_ALBUM)
        compose.waitForIdle()
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.SWITCH_LIBRARY, counter))
    }
}
