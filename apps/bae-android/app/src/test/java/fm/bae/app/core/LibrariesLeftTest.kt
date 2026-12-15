package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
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

/** The person goes back from the Libraries screen, and the library screen shows again. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = TwoLibrariesTestApp::class, qualifiers = "w411dp-h914dp")
class LibrariesLeftTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun theLibraryScreenShowsAgain() {
        compose.launched(compose.activity.application as BaeTestApp)
        compose.openLibraries()

        val counter = compose.counting { compose.onNodeWithContentDescription("Back to library").performClick() }

        compose.onNodeWithContentDescription("More options").assertIsDisplayed()
        compose.waitUntilShown(TWELVE_DISC_ALBUM)
        assertEquals(emptyList<String>(), WorkBudgets.overBudget(Interaction.BACK_FROM_LIBRARIES, counter))
    }
}
