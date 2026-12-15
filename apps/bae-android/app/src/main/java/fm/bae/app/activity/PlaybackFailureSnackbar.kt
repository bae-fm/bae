package fm.bae.app.activity

import androidx.compose.material3.SnackbarDuration
import androidx.compose.material3.SnackbarHostState
import androidx.compose.material3.SnackbarResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.ui.res.stringResource
import fm.bae.app.DisplayError
import fm.bae.app.R
import kotlinx.coroutines.flow.StateFlow
import uniffi.bae_bridge_playback.BridgeAudioOutputProblem
import uniffi.bae_bridge_playback.BridgeCastReceiver
import uniffi.bae_bridge_playback.BridgePlaybackErrorReason

/**
 * The session's playback failure, as a snackbar. A playback failure has no screen of its own: its snackbar shows
 * wherever the person is while the session's playbackFailure holds a failure, and a later failure replaces it. When
 * the person closes the snackbar or it times out, the app dismisses the failure. An AirPlay receiver that no longer
 * accepts this device offers Pair again…, which casts to it again.
 */
@Composable
fun PlaybackFailureSnackbar(
    failures: StateFlow<BridgePlaybackErrorReason?>,
    snackbarHostState: SnackbarHostState,
    displayError: (BridgePlaybackErrorReason) -> DisplayError?,
    onPairAgain: (BridgeCastReceiver) -> Unit,
    onDismiss: () -> Unit,
) {
    val playbackFailure by failures.collectAsState()
    val pairAgainLabel = stringResource(R.string.cast_pair_again)
    LaunchedEffect(failures, playbackFailure, snackbarHostState) {
        val failure = playbackFailure ?: return@LaunchedEffect
        val error = displayError(failure) ?: return@LaunchedEffect
        val pairingLost =
            (failure as? BridgePlaybackErrorReason.AudioOutput)?.problem as? BridgeAudioOutputProblem.AirPlayPairingLost
        val result =
            snackbarHostState.showSnackbar(
                message = error.line,
                actionLabel = pairingLost?.let { pairAgainLabel },
                withDismissAction = true,
                duration = SnackbarDuration.Long,
            )
        // Cast before dismissing: the dismissal ends this effect once core clears the failure.
        if (result == SnackbarResult.ActionPerformed && pairingLost != null) {
            onPairAgain(pairingLost.receiver)
        }
        onDismiss()
    }
}
