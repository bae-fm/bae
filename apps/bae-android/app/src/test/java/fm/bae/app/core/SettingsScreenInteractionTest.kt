package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.SettingsFakeApp
import fm.bae.app.ui.work.Interaction
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_shared.bridgeDiscogsApiNotice

/** Each interaction with the settings list, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class SettingsScreenInteractionTest : SettingsInteraction() {
    @Test
    fun settingsOpensFromThePersonsMenuAndListsItsPages() {
        val counter =
            compose.counting {
                compose.openSettings()
            }

        for (row in listOf("Appearance", "Library", "Playback", "Transfers", "Storage", "About")) {
            compose.onNodeWithText(row).assertIsDisplayed()
        }
        assertWithinBudget(Interaction.OPEN_SETTINGS, counter)
    }

    @Test
    fun theAppearanceRowOpensItsPage() {
        compose.openSettings()

        val counter = compose.counting { compose.clickText("Appearance") }

        for (row in listOf("Theme", "Tone", "Accent")) compose.onNodeWithText(row).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_APPEARANCE, counter)
    }

    @Test
    fun thePlaybackRowOpensItsPage() {
        compose.openSettings()

        val counter = compose.counting { compose.clickText("Playback") }

        compose.onNodeWithText("Pause between sides and discs").assertIsDisplayed()
        compose.onNodeWithText("Loudness").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_PLAYBACK, counter)
    }

    @Test
    fun theTransfersRowOpensItsScreen() {
        compose.openSettings()

        val counter = compose.counting { compose.clickText("Transfers") }

        compose.onNodeWithText("Pin over Wi-Fi only").assertIsDisplayed()
        compose.onNodeWithText("Pins at once").assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_TRANSFERS, counter)
    }

    @Test
    fun theAboutRowOpensItsPage() {
        compose.openSettings()

        val counter = compose.counting { compose.clickText("About") }

        compose.onNodeWithText("Version").assertIsDisplayed()
        compose.onNodeWithText(bridgeDiscogsApiNotice()).assertIsDisplayed()
        assertWithinBudget(Interaction.OPEN_ABOUT, counter)
    }

    @Test
    fun backFromAPageShowsTheSettingsListAgain() {
        compose.openSettings()
        compose.clickText("About")

        val counter = compose.counting { compose.onNodeWithContentDescription("Back").performClick() }

        compose.onNodeWithText("Storage").assertIsDisplayed()
        assertWithinBudget(Interaction.BACK_FROM_SETTINGS_PAGE, counter)
    }
}
