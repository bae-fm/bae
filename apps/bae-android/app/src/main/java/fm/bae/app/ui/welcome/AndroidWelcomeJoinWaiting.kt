package fm.bae.app.ui.welcome

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidMatchCode
import fm.bae.app.ui.components.AndroidScreen
import fm.bae.app.ui.components.AndroidStep
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeInviteInfo

/**
 * A join: "Tell <inviter> this code" over the confirmation number with the
 * line it waits on while it waits for approval, with no way to cancel, since
 * its request may be sent; in every other state the library's name over what
 * the join is doing, and Cancel while it can be.
 */
@Composable
internal fun AndroidWelcomeJoinWaiting(
    step: OnboardingStep.Running,
    invite: BridgeInviteInfo,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    AndroidScreen(
        title = stringResource(R.string.onboarding_join_library),
        onBack = onBack,
        modifier = modifier.fillMaxSize().countsLayout("AndroidWelcomeJoinWaiting"),
    ) {
        JoinSteps(step, invite, onCancel)
    }
}

/**
 * What the join shows under its bar; it reads the approval wait here, so the screen above runs no more when it
 * comes.
 */
@Composable
private fun ColumnScope.JoinSteps(
    step: OnboardingStep.Running,
    invite: BridgeInviteInfo,
    onCancel: () -> Unit,
) {
    val waiting = step.approvalWait.value
    if (waiting != null) {
        AndroidStep(
            title = stringResource(R.string.onboarding_tell_code, invite.inviter),
            modifier = Modifier.weight(1f),
        ) {
            AndroidMatchCode(
                waiting.confirmation,
                waiting = stringResource(R.string.onboarding_waiting_for_inviter, invite.inviter),
            )
            KeepingComputerAwayWhileTrying(step)
        }
    } else {
        AndroidStep(title = invite.libraryName, modifier = Modifier.weight(1f)) {
            Column(horizontalAlignment = Alignment.CenterHorizontally) {
                RunningLines(step)
            }
            KeepingComputerAwayWhileTrying(step)
            CancelWhileAllowed(step.cancellable, onCancel)
        }
    }
}
