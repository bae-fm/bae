package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person chooses Details… on a library's row of the Libraries screen, and a sheet shows its sync status and storage. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryDetailsOpenedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theSheetShowsTheLibrarysStatus() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()
        compose.onAllNodesWithContentDescription("More")[1].performClick()
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText("Details…").performClick() }

        compose.waitUntilShown("Status")
        compose.requireShown("Last synced")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.OPEN_LIBRARY_DETAILS, counter))
    }
}
