package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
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

/** The person chooses Libraries in the library screen's ⋮ menu, and the Libraries screen lists each library on the device. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class LibrariesScreenOpensTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theScreenListsTheDevicesLibraries() {
        val app = compose.activity.application as BaeTestApp
        compose.launched(app)
        compose.onNodeWithContentDescription("More options").performClick()
        compose.waitForIdle()

        val counter = compose.counting { compose.onNodeWithText("Libraries").performClick() }

        compose.requireShown("Libraries")
        compose.requireShown(SECOND_LIBRARY)
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.OPEN_LIBRARIES, counter))
    }
}
