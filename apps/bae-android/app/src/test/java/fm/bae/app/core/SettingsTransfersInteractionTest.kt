package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelectable
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.activity.MainActivity
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Transfers screen, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SettingsTransfersInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openTransfers() {
        compose.startOnTheLibrary()
        compose.openSettings()
        compose.clickText("Transfers")
    }

    @Test
    fun theSwitchChangesWhetherPinsWaitForWifi() {
        openTransfers()

        val counter = compose.counting { compose.toggle("Pin over Wi-Fi only") }

        assertWithinBudget(Interaction.TOGGLE_WIFI_ONLY, counter)
    }

    @Test
    fun thePinsAtOnceRowOffersCountsAndShowsTheOnePicked() {
        openTransfers()

        val counter =
            compose.counting {
                compose.clickText("Pins at once")
                compose.onNode(hasText("1") and isSelectable()).performClick()
                compose.waitUntilShows(hasText("1") and !isSelectable())
            }

        compose.onNodeWithText("Pins at once").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_PINS_AT_ONCE, counter)
    }
}
