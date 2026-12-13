package fm.bae.app.shots

import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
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
import fm.bae.app.ui.components.AndroidSnackbarOverlay
import fm.bae.app.ui.components.DialogParts
import fm.bae.app.ui.components.LocalSnackbarLift
import fm.bae.app.ui.components.SnackbarLift
import fm.bae.app.ui.playback.CastBarButton
import fm.bae.app.ui.playback.CastPickerContent
import fm.bae.app.ui.playback.castCodeDialogParts
import fm.bae.app.ui.playback.castPickerHeading
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.Test
import uniffi.bae_bridge.BridgeAirPlayCode
import uniffi.bae_bridge.BridgeAirPlayCodeAsked
import uniffi.bae_bridge.BridgeAirPlayCodeRefused
import uniffi.bae_bridge.BridgeAirPlayCodeRequest
import uniffi.bae_bridge.BridgeAudioOutputProblem
import uniffi.bae_bridge.BridgeCastReceiver
import uniffi.bae_bridge.BridgeListedCastReceiver
import uniffi.bae_bridge.BridgePlaybackErrorReason
import uniffi.bae_bridge.BridgeRendererKind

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

    private val pin =
        BridgeAirPlayCodeRequest(
            code = BridgeAirPlayCode.Pin(digits = 4u),
            why = BridgeAirPlayCodeAsked.FIRST_PAIRING,
            lastTry = null,
        )

    /** The Play on picker with Living Room playing and the other receivers available. */
    @Test
    fun androidPlaybackCastPicker() =
        shot("android.playback.cast-picker") {
            Picker(receivers = playingReceivers, attemptState = null)
        }

    /** Kitchen has held bae's request for five seconds while its owner decides, with Living Room playing. */
    @Test
    fun androidPlaybackCastPickerOwnerDeciding() =
        shot("android.playback.cast-picker.owner-deciding") {
            Picker(
                receivers = playingReceivers,
                attemptState = CastStart.Connecting(kitchen, ownerDeciding = true),
            )
        }

    @Test
    fun androidPlaybackCastPin() =
        shot("android.playback.cast-pin") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(pin, "core.airplay.code.message.pin_first", typed = "48")
            }
        }

    @Test
    fun androidPlaybackCastPinOverApp() =
        shot("android.playback.cast-pin.over-app") {
            InPlaceDialogScene(behind = { PlayingLibraryScreen() }) {
                dialog(pin, "core.airplay.code.message.pin_first", typed = "48")
            }
        }

    @Test
    fun androidPlaybackCastPinPairing() =
        shot("android.playback.cast-pin.pairing") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(pin, "core.airplay.code.message.pin_first", typed = "4821", pairing = true)
            }
        }

    @Test
    fun androidPlaybackCastPinWrongCode() =
        shot("android.playback.cast-pin.wrong-code") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(
                    pin.copy(lastTry = BridgeAirPlayCodeRefused.WRONG_CODE),
                    "core.airplay.code.message.pin_after_wrong",
                    typed = "4821",
                    fieldKey = "core.airplay.code.field.pin_wrong",
                )
            }
        }

    @Test
    fun androidPlaybackCastPinPassword() =
        shot("android.playback.cast-pin.password") {
            InPlaceDialogScene(behind = { Picker() }) {
                dialog(
                    pin.copy(code = BridgeAirPlayCode.Password),
                    "core.airplay.code.message.password",
                    typed = "gardenwall",
                )
            }
        }

    @Test
    fun androidPlaybackCastPinRefused() =
        shot("android.playback.cast-pin.refused") {
            Picker(
                attemptState =
                    CastStart.Failure(
                        lockedOutError(),
                        refusedBy = "Kitchen",
                    ),
            )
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

    /** The library and its snackbar host after the cast picker has closed. */
    @Composable
    private fun LibraryWithSnackbar(show: @Composable (SnackbarHostState) -> Unit) {
        val host = remember { SnackbarHostState() }
        val lift = remember { SnackbarLift() }
        ScreenScene {
            CompositionLocalProvider(LocalSnackbarLift provides lift) {
                PlayingLibraryScreen(nowPlayingBar = { Bar(playingLowTideHours) })
            }
            AndroidSnackbarOverlay(state = host, lift = lift)
            show(host)
        }
    }

    @Composable
    private fun lockedOutError() =
        DisplayError(
            LocalContext.current.coreString("core.error.category.airplay_locked_out", mapOf("receiver" to kitchen.name)),
        )

    /**
     * The cast picker over the library listing [receivers], with the current [attemptState].
     */
    @Composable
    private fun Picker(
        receivers: List<BridgeListedCastReceiver> = this.receivers,
        attemptState: CastStart.AttemptState? = CastStart.Connecting(kitchen, ownerDeciding = false),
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
                attemptState = attemptState,
                endedFailure = null,
                onCast = {},
                onDisconnect = {},
            )
        }
    }

    /** The pairing dialog asking [request] of Kitchen with core's line [messageKey], its field holding [typed]. */
    @Composable
    private fun dialog(
        request: BridgeAirPlayCodeRequest,
        messageKey: String,
        typed: String,
        pairing: Boolean = false,
        fieldKey: String? = null,
    ): DialogParts {
        val context = LocalContext.current
        return castCodeDialogParts(
            receiver = "Kitchen",
            message = context.coreString(messageKey),
            request = request,
            pairing = pairing,
            code = typed,
            fieldLine = fieldKey?.let { context.coreString(it) },
            onCodeChange = {},
            onPair = {},
            onCancel = {},
        )
    }
}

private fun receiver(
    name: String,
    kind: BridgeRendererKind,
) = BridgeCastReceiver(id = "id-$name", name = name, kind = kind, model = null, address = "192.168.1.42", takesVolume = true)
