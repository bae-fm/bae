package fm.bae.app.ui.welcome

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidMatchCode
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidStep
import fm.bae.app.ui.work.countsLayout

/**
 * This device waiting to be added from another of the person's devices: the
 * [confirmation] number to check against the one that device shows, and the
 * line it waits on, over a [notice] when something holds the wait up. No way
 * to cancel, since the request may be sent: Back leaves the screen, which ends
 * the pairing.
 */
@Composable
fun AndroidWelcomeAddThisDeviceWaiting(
    confirmation: String,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
    notice: @Composable () -> Unit = {},
) {
    AndroidScreen(
        title = stringResource(R.string.onboarding_add_device),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidWelcomeAddThisDeviceWaiting"),
    ) {
        AndroidStep(
            title = stringResource(R.string.pair_check_title),
            text = stringResource(R.string.pair_check_text),
            modifier = Modifier.weight(1f),
        ) {
            AndroidMatchCode(confirmation, waiting = stringResource(R.string.pair_waiting))
            notice()
        }
    }
}

/**
 * A pairing that ended without letting this device in: one step that says so
 * and what to do. OK and Back return to the code screen.
 */
@Composable
fun AndroidWelcomeAddThisDeviceEnded(
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.onboarding_add_device),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidWelcomeAddThisDeviceEnded"),
    ) {
        AndroidStep(
            title = stringResource(R.string.pair_ended_title),
            text = stringResource(R.string.pair_ended_text),
            top = true,
        ) {
            AndroidButton(
                onClick = onBack,
                large = true,
                modifier = Modifier.fillMaxWidth(),
            ) { Text(stringResource(R.string.onboarding_ok)) }
        }
    }
}
