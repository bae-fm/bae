package fm.bae.app.core

import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.ui.work.Interaction
import fm.bae.app.ui.work.WorkBudgets
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** The person chooses Remove… on the open library's row of the Libraries screen: the library closes, and the welcome asks whether to remove it. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class OpenLibraryLeftTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theWelcomeAsksToRemoveTheLibrary() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()

        // The app closes the library and lists the device's libraries on its own threads, which the app's waits do
        // not count, so the interaction ends when the welcome's question shows.
        val counter =
            compose.counting {
                compose.chooseRemoveOnOpenLibrary()
                compose.waitUntilShown(REMOVE_ASK, substring = true)
            }

        compose.requireShown("Cancel")
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.LEAVE_OPEN_LIBRARY, counter))
    }
}
