package fm.bae.app.core

import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onAllNodesWithText
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person confirms the welcome's question to remove the library they left, and the library leaves the device. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class LibraryRemovalConfirmedTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryLeavesTheDevice() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()
        compose.chooseRemoveOnOpenLibrary()
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText("Remove").performClick() }

        compose.onAllNodesWithText(LIBRARIES_LISTED).assertCountEquals(0)
        compose.requireShown("Enter code")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.CONFIRM_LIBRARY_REMOVAL, counter))
    }
}
