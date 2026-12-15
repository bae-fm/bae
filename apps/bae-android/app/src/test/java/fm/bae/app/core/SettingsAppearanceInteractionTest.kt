package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.ui.appearance.AccentChoice
import fm.bae.app.ui.appearance.AppearanceMode
import fm.bae.app.ui.appearance.SurfaceTone
import fm.bae.app.ui.appearance.appearanceFile
import fm.bae.app.ui.appearance.readAppearancePreferences
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Appearance page, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class SettingsAppearanceInteractionTest : SettingsInteraction() {
    private fun openAppearance() {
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
        assertEquals(AppearanceMode.DARK, readAppearancePreferences(appearanceFile(compose.activity)).mode)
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
        assertEquals(SurfaceTone.SLATE, readAppearancePreferences(appearanceFile(compose.activity)).tone)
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
        assertEquals(AccentChoice.PINK, readAppearancePreferences(appearanceFile(compose.activity)).accent)
        assertWithinBudget(Interaction.SET_ACCENT, counter)
    }
}
