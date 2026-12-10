package fm.bae.app.core

import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsOff
import androidx.compose.ui.test.assertIsOn
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isOff
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.junit4.v2.createAndroidComposeRule
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BaeTestApp
import fm.bae.app.MainActivity
import fm.bae.app.RECEIVER_NAMES
import fm.bae.app.ui.work.Interaction
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config

/** Each interaction with the Playback page, in the app's own activity on the real core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = BaeTestApp::class, qualifiers = "w411dp-h914dp")
class SettingsPlaybackInteractionTest {
    @get:Rule
    val compose = createAndroidComposeRule<MainActivity>()

    private fun openPlayback() {
        compose.startOnTheLibrary()
        compose.openSettings()
        compose.clickText("Playback")
    }

    @Test
    fun theSwitchChangesWhetherPlaybackPausesBetweenSides() {
        openPlayback()

        val counter = compose.counting { compose.toggle("Pause between sides and discs") }

        assertWithinBudget(Interaction.TOGGLE_PAUSE_BETWEEN_SIDES, counter)
    }

    @Test
    fun theCountdownRowOffersLengthsAndShowsTheOnePicked() {
        openPlayback()

        val counter =
            compose.counting {
                compose.clickText("Never")
                compose.clickText("After 15 seconds")
                compose.waitUntilShows(hasText("After 15 seconds"))
            }

        compose.onNodeWithText("After 15 seconds").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_RESUME_COUNTDOWN, counter)
    }

    @Test
    fun theSwitchChangesWhetherThePhoneRestoresPlaybackOnLaunch() {
        openPlayback()

        val counter = compose.counting { compose.toggle("Restore on launch") }

        assertWithinBudget(Interaction.TOGGLE_RESTORE_ON_LAUNCH, counter)
    }

    @Test
    fun aLoudnessChoiceIsSelected() {
        openPlayback()

        val counter =
            compose.counting {
                compose.clickText("Per album")
                compose.waitUntilShows(hasText("Per album") and isSelected())
            }

        assertWithinBudget(Interaction.SET_LOUDNESS, counter)
    }

    @Test
    fun theSwitchTurnsPlayOnOtherDevicesOnAndTheReceiversShow() {
        openPlayback()

        val counter =
            compose.counting {
                compose.toggle("Play on other devices")
                RECEIVER_NAMES.forEach { compose.waitForText(it) }
            }

        compose.onNodeWithText("Receivers on your network").assertIsDisplayed()
        assertWithinBudget(Interaction.TOGGLE_PLAY_ON, counter)
    }

    @Test
    fun theConversionRowOffersFormatsAndShowsTheOnePicked() {
        openPlayback()
        compose.toggle("Play on other devices")
        // The receivers arrive from core after the switch; the row's menu opens over the page they have settled.
        RECEIVER_NAMES.forEach { compose.waitForText(it) }
        // The receivers push the row below the page's fold.
        compose.onNodeWithText("Convert to").performScrollTo()
        compose.waitForIdle()

        val counter =
            compose.counting {
                compose.clickText("Convert to")
                compose.clickText("WAV (lossless)")
                compose.waitUntilShows(hasText("WAV (lossless)"))
            }

        compose.onNodeWithText("WAV (lossless)").assertIsDisplayed()
        assertWithinBudget(Interaction.SET_CAST_CONVERSION, counter)
    }
}
