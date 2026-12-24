package fm.bae.app.core

import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsFocused
import androidx.compose.ui.test.hasText
import androidx.compose.ui.test.isSelected
import androidx.compose.ui.test.onNodeWithContentDescription
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.performTextInput
import androidx.compose.ui.text.AnnotatedString
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.RECEIVER_NAMES
import fm.bae.app.RestorePlaybackPref
import fm.bae.app.SettingsFakeApp
import fm.bae.app.fakecore.CastDiscoveryCall
import fm.bae.app.fakecore.SettingsCall
import fm.bae.app.ui.work.Interaction
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.annotation.Config
import uniffi.bae_bridge_playback.BridgeAirPlayCode
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAsked
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRefused
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.BridgeBrowsingFor
import uniffi.bae_bridge_settings.BridgeLoudness
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeSidePauseCountdown

/** Each interaction with the Playback page and the pairing dialog a receiver on it brings, in the app's own activity over the fake core. */
@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35], application = SettingsFakeApp::class, qualifiers = "w411dp-h914dp")
class SettingsPlaybackInteractionTest : SettingsInteraction() {
    private fun openPlayback() {
        compose.openSettings()
        compose.clickText("Playback")
    }

    /** Casts to a receiver that makes [requests], the first for a PIN, and types the PIN. */
    private fun typePinForReceiver(vararg requests: BridgeAirPlayCodeRequest) {
        openPlayback()
        compose.toggle("Play on other devices")
        playback.askForCodes("receiver-0", *requests)
        compose.clickText(RECEIVER_NAMES[0])
        compose.onNodeWithContentDescription("PIN").performTextInput("4821")
        compose.waitForIdle()
    }

    private fun request(
        code: BridgeAirPlayCode,
        lastTry: BridgeAirPlayCodeRefused? = null,
    ) = BridgeAirPlayCodeRequest(code, BridgeAirPlayCodeAsked.FIRST_PAIRING, lastTry)

    @Test
    fun aPasswordAskedForAfterAPinStartsEmptyWithTheKeyboard() {
        typePinForReceiver(request(BridgeAirPlayCode.PIN), request(BridgeAirPlayCode.PASSWORD))

        perform(Interaction.PAIR_AIRPLAY_PIN_THEN_PASSWORD, { compose.clickText("Pair") }) {
            compose
                .onNodeWithText("Password")
                .assert(SemanticsMatcher.expectValue(SemanticsProperties.EditableText, AnnotatedString("")))
                .assertIsFocused()
            assertEquals(listOf("4821"), playback.codesEntered)
        }
    }

    @Test
    fun aRefusedPinStaysInTheFieldUnderWhyItWasRefused() {
        typePinForReceiver(
            request(BridgeAirPlayCode.PIN),
            request(BridgeAirPlayCode.PIN, BridgeAirPlayCodeRefused.WRONG_CODE),
        )

        perform(Interaction.PAIR_AIRPLAY_REFUSED_PIN, { compose.clickText("Pair") }) {
            compose.onNodeWithText("That PIN did not match.").assertIsDisplayed()
            compose
                .onNodeWithContentDescription("PIN")
                .assert(SemanticsMatcher.expectValue(SemanticsProperties.EditableText, AnnotatedString("4821")))
            assertEquals(listOf("4821"), playback.codesEntered)
        }
    }

    @Test
    fun theSwitchChangesWhetherPlaybackPausesBetweenSides() {
        openPlayback()

        val counter = compose.counting { compose.toggle("Pause between sides and discs") }

        assertEquals(listOf(SettingsCall.PauseBetweenSides(true)), settings.calls)
        assertWithinBudget(Interaction.TOGGLE_PAUSE_BETWEEN_SIDES, counter)
    }

    @Test
    fun theCountdownRowOffersLengthsAndShowsTheOnePicked() {
        openPlayback()
        compose.toggle("Pause between sides and discs")

        val counter =
            compose.counting {
                compose.clickText("Resume automatically")
                compose.clickText("After 15 seconds")
                compose.waitUntilShows(hasText("After 15 seconds"))
            }

        compose.onNodeWithText("After 15 seconds").assertIsDisplayed()
        assertEquals(SettingsCall.Countdown(BridgeSidePauseCountdown.SECONDS15), settings.calls.last())
        assertWithinBudget(Interaction.SET_RESUME_COUNTDOWN, counter)
    }

    @Test
    fun theSwitchChangesWhetherThePhoneRestoresPlaybackOnLaunch() {
        openPlayback()

        val counter = compose.counting { compose.toggle("Restore on launch") }

        assertFalse(RestorePlaybackPref.load(compose.activity))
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

        assertEquals(listOf(SettingsCall.Loudness(BridgeLoudness.ALBUM)), settings.calls)
        assertWithinBudget(Interaction.SET_LOUDNESS, counter)
    }

    @Test
    fun theSwitchTurnsPlayOnOtherDevicesOnAndTheReceiversShow() {
        openPlayback()

        perform(Interaction.TOGGLE_PLAY_ON, { compose.toggle("Play on other devices") }) {
            RECEIVER_NAMES.forEach { compose.onNodeWithText(it).assertExists() }
            compose.onNodeWithText("Receivers on your network").assertIsDisplayed()
            assertEquals(listOf(true), playback.enabledCalls)
            assertEquals(listOf(CastDiscoveryCall.Start(BridgeBrowsingFor.SETTINGS_PAGE)), playback.discoveryCalls)
        }
    }

    @Test
    fun theSwitchTurnsPlayOnOtherDevicesOffAndHidesTheReceivers() {
        openPlayback()
        compose.toggle("Play on other devices")
        compose.onNodeWithText("Receivers on your network").assertIsDisplayed()
        val togglesBefore = playback.enabledCalls.size
        val discoveryBefore = playback.discoveryCalls.size

        perform(Interaction.TOGGLE_PLAY_OFF, { compose.toggle("Play on other devices") }) {
            RECEIVER_NAMES.forEach { compose.onNodeWithText(it).assertDoesNotExist() }
            compose.onNodeWithText("Receivers on your network").assertDoesNotExist()
            assertEquals(listOf(false), playback.enabledCalls.drop(togglesBefore))
            assertEquals(listOf(CastDiscoveryCall.Stop(BridgeBrowsingFor.SETTINGS_PAGE)), playback.discoveryCalls.drop(discoveryBefore))
        }
    }

    @Test
    fun theConversionRowOffersFormatsAndShowsTheOnePicked() {
        openPlayback()
        compose.toggle("Play on other devices")
        // The receivers arrive from core after the switch; the row's menu opens over the page they have settled.
        RECEIVER_NAMES.forEach { compose.onNodeWithText(it).assertExists() }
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
        assertEquals(listOf(BridgeCastTranscodeFormat.WAV), playback.formatCalls)
        assertWithinBudget(Interaction.SET_CAST_CONVERSION, counter)
    }
}
