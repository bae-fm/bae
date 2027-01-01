package fm.bae.app.shots

import androidx.compose.material3.SnackbarHostState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.activity.PlaybackFailureSnackbar
import fm.bae.app.activity.showBugSnackbar
import fm.bae.app.activity.showSessionMessageSnackbar
import fm.bae.app.data.SessionMessage
import fm.bae.app.displayError
import fm.bae.app.ui.components.AndroidSnackbarOverlay
import fm.bae.app.ui.components.LocalSnackbarLift
import fm.bae.app.ui.components.SnackbarLift
import kotlinx.coroutines.flow.MutableStateFlow
import org.junit.Test
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason
import uniffi.bae_bridge_shared.BridgeOriginalProblem

/** The shots of the android.errors.snackbar.* boards: the albums library screen with the app's one snackbar over it. */
class ErrorsBoardShots : BaeBoardShot() {
    @Test
    fun androidErrorsSnackbarBug() =
        shot("android.errors.snackbar.bug", enterMillis = SNACKBAR_ENTER_MILLIS) {
            LibraryWithSnackbar { state ->
                val context = LocalContext.current
                LaunchedEffect(Unit) { showBugSnackbar(state, context) }
            }
        }

    /** The snackbar that [PlaybackFailureSnackbar] shows for a track that is not on this device and cannot be fetched. */
    @Test
    fun androidErrorsSnackbarPlayFailed() =
        shot("android.errors.snackbar.play-failed", enterMillis = SNACKBAR_ENTER_MILLIS) {
            PlayFailure(BridgePlaybackErrorReason.SyncDisconnected)
        }

    /** The snackbar for a track that only Ana’s Mac has, while that computer does not answer. */
    @Test
    fun androidErrorsSnackbarPlayNoAnswer() =
        shot("android.errors.snackbar.play-no-answer", enterMillis = SNACKBAR_ENTER_MILLIS) {
            PlayFailure(BridgePlaybackErrorReason.ComputerNotReached(KeptLibrary.COMPUTER))
        }

    /** The snackbar for a track whose file is missing on Ana’s Mac, which keeps the library. */
    @Test
    fun androidErrorsSnackbarPlayOriginalMissing() =
        shot("android.errors.snackbar.play-original-missing", enterMillis = SNACKBAR_ENTER_MILLIS) {
            PlayFailure(
                BridgePlaybackErrorReason.OriginalUnavailable(
                    track = "Harbor Lights",
                    computer = KeptLibrary.COMPUTER,
                    problem = BridgeOriginalProblem.MISSING,
                ),
            )
        }

    @Test
    fun androidErrorsSnackbarRetry() =
        shot("android.errors.snackbar.retry", enterMillis = SNACKBAR_ENTER_MILLIS) {
            LibraryWithSnackbar { state ->
                val retry = stringResource(R.string.retry)
                val message = SessionMessage(DisplayError("Could not reach the cloud."), retry = {})
                LaunchedEffect(Unit) { showSessionMessageSnackbar(state, message, retry) }
            }
        }
}

/** The library with the snackbar that says why a track did not play. */
@Composable
private fun PlayFailure(reason: BridgePlaybackErrorReason) =
    LibraryWithSnackbar { state ->
        val context = LocalContext.current
        PlaybackFailureSnackbar(
            failures = remember { MutableStateFlow<BridgePlaybackErrorReason?>(reason) },
            snackbarHostState = state,
            displayError = context::displayError,
            onPairAgain = {},
            onDismiss = {},
        )
    }

/** The library with the bar playing and the snackbar host over it; [show] shows a message in the host's state. */
@Composable
internal fun LibraryWithSnackbar(show: @Composable (SnackbarHostState) -> Unit) {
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
