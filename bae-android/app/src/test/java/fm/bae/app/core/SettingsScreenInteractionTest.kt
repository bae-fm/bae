package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the settings list, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SettingsScreenInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    @Test
    fun settingsOpensFromThePersonsMenuAndListsItsPages() {
        compose.startOnTheLibrary()

        val counter =
            compose.counting {
                compose.openSettings()
            }

        for (row in listOf("Appearance", "Library", "Playback", "Transfers", "Storage", "About")) {
            compose.onNodeWithText(row).assertIsDisplayed()
        }
        assertWithinBudget(Interaction.OPEN_SETTINGS, counter)
    }
}
