package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Appearance page, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SettingsAppearanceInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openAppearance() {
        compose.startOnTheLibrary()
        compose.openSettings()
        compose.clickText("Appearance")
    }

    @Test
    fun theThemeRowOpensItsChoicesAndAChoiceIsShownUnderTheRow() {
        openAppearance()

        val counter =
            compose.counting {
                compose.clickText("Theme")
                compose.clickText("Dark")
            }

        compose.onNodeWithText("Dark").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_THEME, counter)
    }

    @Test
    fun theToneRowOpensItsChoicesAndAChoiceIsShownUnderTheRow() {
        openAppearance()

        val counter =
            compose.counting {
                compose.clickText("Tone")
                compose.clickText("Slate")
            }

        compose.onNodeWithText("Slate").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_TONE, counter)
    }

    @Test
    fun aSwatchChoosesTheAccentAndTheRowNamesIt() {
        openAppearance()

        val counter =
            compose.counting {
                compose.onNodeWithContentDescription("Pink").performClick()
            }

        compose.onNodeWithText("Pink").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_ACCENT, counter)
    }
}
