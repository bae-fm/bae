package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.SECOND_LIBRARY
import fm.bae.app.TwoLibrariesTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person confirms the removal of a library that is not open, and its row leaves the Libraries screen while the open library stays open. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class OtherLibraryRemovalConfirmedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryLeavesTheListAndTheOpenOneStays() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()
        compose.chooseOnOtherLibrary("Remove…")
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText("Remove").performClick() }

        compose.onAllNodesWithText(SECOND_LIBRARY).assertCountEquals(0)
        compose.requireShown("Libraries")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.CONFIRM_OTHER_LIBRARY_REMOVAL, counter))
    }
}
