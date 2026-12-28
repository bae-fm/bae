package fm.bae.app.shots

import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.BridgeFixtures
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.activity.PlaybackFailureSnackbar
import fm.bae.app.activity.showSessionMessageSnackbar
import fm.bae.app.coreString
import fm.bae.app.data.CastStart
import fm.bae.app.data.SessionMessage
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.playback.CastBarButton
import fm.bae.app.ui.playback.CastPickerContent
import fm.bae.app.ui.playback.castPickerHeading
import fm.bae.app.ui.playback.castPinDialogParts
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.Test
import uniffi.bae_bridge_playback.BridgeAirPlayCode
import uniffi.bae_bridge_playback.BridgeAirPlayCodeAsked
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRefused
import uniffi.bae_bridge_playback.BridgeAirPlayCodeRequest
import uniffi.bae_bridge_playback.BridgeAudioOutputProblem
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgeListedCastReceiver
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_playback.BridgeRendererKind

/**
 * The pairing boards' shots: the dialog that asks for an AirPlay receiver's PIN or password, over the cast picker
 * or over the library, its refusal and lost-pairing messages, and the picker while a receiver waits for its owner.
 */
class CastPinBoardShots : BaeBoardShot() {
    private val livingRoom = receiver("Living Room", BridgeRendererKind.CAST)
    private val kitchen = receiver("Kitchen", BridgeRendererKind.AIR_PLAY)
    private val den = receiver("Den receiver", BridgeRendererKind.DLNA)

    private val receivers = BridgeFixtures.listedReceivers(found = listOf(livingRoom, kitchen, den))

    private val playingReceivers = BridgeFixtures.listedReceivers(casting = livingRoom, found = listOf(kitchen, den))

    /** The Play on picker with Living Room playing and the other receivers available. */
    @Test
    fun androidPlaybackCastPicker() =
        shot("android.playback.cast-picker") {
            Picker(receivers = playingReceivers, connecting = null)
        }

    /** Kitchen has held bae's request for five seconds while its owner decides, with Living Room playing. */
    @Test
    fun androidPlaybackCastPickerOwnerDeciding() =
        shot("android.playback.cast-picker.owner-deciding", enterMillis = SPINNER_ARC_MILLIS) {
            Picker(
                receivers = playingReceivers,
                connecting = CastStart.Connecting(kitchen, ownerDeciding = true),
            )
        }

    /** The library with the bar's cast button on, playing on Living Room. */
    @Test
    fun androidPlaybackCasting() =
        shot("android.playback.casting") {
            ScreenScene {
                PlayingLibraryScreen(nowPlayingBar = { Bar(playing, castButton = { CastBarButton(casting = true, onClick = {}) }) })
            }
        }

    @Test
    fun androidPlaybackCastPin() =
        shot("android.playback.cast-pin") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(typed = "48")
            }
        }

    @Test
    fun androidPlaybackCastPinOverApp() =
        shot("android.playback.cast-pin.over-app") {
            InPlaceDialogScene(behind = { PlayingLibraryScreen() }) {
                dialog(typed = "48")
            }
        }

    @Test
    fun androidPlaybackCastPinPairing() =
        shot("android.playback.cast-pin.pairing", enterMillis = SPINNER_ARC_MILLIS) {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(typed = "4821", pairing = true)
            }
        }

    @Test
    fun androidPlaybackCastPinWrongCode() =
        shot("android.playback.cast-pin.wrong-code") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(
                    typed = "4821",
                    lastTry = BridgeAirPlayCodeRefused.WRONG_CODE,
                )
            }
        }

    @Test
    fun androidPlaybackCastPinPassword() =
        shot("android.playback.cast-pin.password") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(
                    typed = "gardenwall",
                    kind = BridgeAirPlayCode.PASSWORD,
                )
            }
        }

    @Test
    fun androidPlaybackCastPinRefused() =
        shot("android.playback.cast-pin.refused") {
            Picker(connecting = null, failure = lockedOutError())
        }

    @Test
    fun androidPlaybackCastPinPairingLost() =
        shot("android.playback.cast-pin.pairing-lost", enterMillis = SNACKBAR_ENTER_MILLIS) {
            LibraryWithSnackbar { host ->
                val failures =
                    remember {
                        MutableStateFlow<BridgePlaybackErrorReason?>(
                            BridgePlaybackErrorReason.AudioOutput(BridgeAudioOutputProblem.AirPlayPairingLost(kitchen)),
                        )
                    }
                val line = LocalContext.current.coreString("core.playback.error.airplay_pairing_lost")
                PlaybackFailureSnackbar(
                    failures = failures,
                    snackbarHostState = host,
                    displayError = { DisplayError(line) },
                    onPairAgain = {},
                    onDismiss = {},
                )
            }
        }

    @Test
    fun androidPlaybackCastPinRefusedSnackbar() =
        shot("android.playback.cast-pin.refused-snackbar", enterMillis = SNACKBAR_ENTER_MILLIS) {
            LibraryWithSnackbar { host ->
                val error = lockedOutError()
                val retry = stringResource(R.string.retry)
                LaunchedEffect(host) { showSessionMessageSnackbar(host, SessionMessage(error, retry = null), retry) }
            }
        }

    @Composable
    private fun lockedOutError() =
        DisplayError(
            LocalContext.current.coreString("core.error.category.airplay_locked_out", mapOf("receiver" to kitchen.name)),
            detail = null,
            offersRetry = false,
            refusingReceiver = kitchen.name,
        )

    /**
     * The cast picker over the library listing [receivers], with the cast [connecting] or the [failure] of the last.
     */
    @Composable
    private fun Picker(
        receivers: List<BridgeListedCastReceiver> = this.receivers,
        connecting: CastStart.Connecting? = CastStart.Connecting(kitchen, ownerDeciding = false),
        failure: DisplayError? = null,
    ) {
        SheetScene(
            heading = castPickerHeading(),
            behind = {
                PlayingLibraryScreen(
                    nowPlayingBar = {
                        Bar(playing, castButton = { CastBarButton(casting = receivers.any { it.isCasting }, onClick = {}) })
                    },
                )
            },
        ) {
            CastPickerContent(
                receivers = receivers,
                listsNothing = receivers.isEmpty(),
                connecting = connecting,
                failure = failure,
                endedFailure = null,
                onCast = {},
                onDisconnect = {},
            )
        }
    }

    /** The pairing dialog for Kitchen, with [typed] in its field. */
    @Composable
    private fun dialog(
        typed: String,
        kind: BridgeAirPlayCode = BridgeAirPlayCode.PIN,
        pairing: Boolean = false,
        lastTry: BridgeAirPlayCodeRefused? = null,
    ): DialogParts =
        castPinDialogParts(
            receiver = "Kitchen",
            request = BridgeAirPlayCodeRequest(kind, BridgeAirPlayCodeAsked.FIRST_PAIRING, lastTry),
            pairing = pairing,
            code = typed,
            editedSinceAsked = false,
            onCodeChange = {},
            onPair = {},
            onCancel = {},
        )
}

private fun receiver(
    name: String,
    kind: BridgeRendererKind,
) = BridgeCastReceiver(id = "id-$name", name = name, kind = kind, model = null, address = "192.168.1.42", takesVolume = true)
