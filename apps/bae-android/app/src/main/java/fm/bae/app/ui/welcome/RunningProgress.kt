package fm.bae.app.ui.welcome

import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidProgress
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.components.STEP_LINE_MAX_WIDTH
import fm.bae.app.ui.work.countsLayout

/**
 * A restore or join running: what it waits on now, and Cancel while it can
 * be. A join is a step under the "Join library" bar, whose arrow, [onBack],
 * does what the system's Back does here.
 */
@Composable
fun OnboardingProgress(
    step: OnboardingStep.Running,
    onCancel: () -> Unit,
    modifier: Modifier = Modifier,
    onBack: () -> Unit,
) {
    val invite = (step.from as? OnboardingStep.Invite)?.invite
    if (invite != null) {
        AndroidWelcomeJoinWaiting(
            step = step,
            invite = invite,
            onCancel = onCancel,
            onBack = onBack,
            modifier = modifier.countsLayout("OnboardingProgress"),
        )
        return
    }
    val approval by step.approvalWait
    val waiting = approval
    if (step.from is OnboardingStep.Pair && waiting != null) {
        AndroidWelcomeAddThisDeviceWaiting(
            confirmation = waiting.confirmation,
            onBack = onBack,
            notice = { KeepingComputerAwayWhileTrying(step) },
            modifier = modifier.countsLayout("OnboardingProgress"),
        )
        return
    }
    val title = runningTitle(step.from)
    OnboardingContainer(modifier = modifier.countsLayout("OnboardingProgress")) {
        RunningLines(step, title = title)
        KeepingComputerAwayWhileTrying(step)
        CancelWhileAllowed(step.cancellable, onCancel, gap = ThemeSpace.section + ThemeSpace.edge)
    }
}

/**
 * The line a restore or join shows while it runs: a counted step with its bar
 * (or the open's own step), else a spinner over what it waits on. [title]
 * sits under the spinner and over the status lines.
 */
@Composable
internal fun RunningLines(
    step: OnboardingStep.Running,
    title: String? = null,
) {
    // While the restore's open runs a step, its line stands in for the
    // spinner and the status, which it has moved past.
    val stepping = remember(step.openSteps) { mutableStateOf(false) }
    // A counted step's own bar stands in for the spinner.
    val counting = remember(step.steps) { mutableStateOf(false) }
    AndroidProgress(
        steps = step.openSteps,
        modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
        onStepping = { stepping.value = it },
    ) {
        SpinnerUnlessCounting(counting, gap = ThemeSpace.section)
    }
    title?.let {
        GapWhileStepping(stepping)
        Text(text = it, style = ThemeText.heading.style, textAlign = TextAlign.Center)
        Spacer(modifier = Modifier.height(ThemeSpace.related))
    }
    StatusUnlessStepping(stepping) {
        BootstrapStepLine(
            steps = step.steps,
            modifier = Modifier.widthIn(max = STEP_LINE_MAX_WIDTH),
            onStepping = { counting.value = it },
        ) {
            // Read here, so a new report runs only the lines it changes.
            StatusLines(step.state.value?.status)
        }
    }
}

/** The space over the title while the open's step shows; it reads [stepping] here. */
@Composable
private fun GapWhileStepping(stepping: State<Boolean>) {
    if (stepping.value) Spacer(modifier = Modifier.height(ThemeSpace.section).countsLayout("GapWhileStepping"))
}

/** [content], unless the open's step shows in its place; it reads [stepping] here. */
@Composable
private fun StatusUnlessStepping(
    stepping: State<Boolean>,
    content: @Composable () -> Unit,
) {
    if (!stepping.value) content()
}

/**
 * Cancel, under a [gap], while core says the call can be cancelled; it reads that here, so only this runs when it
 * changes.
 */
@Composable
internal fun CancelWhileAllowed(
    cancellable: State<Boolean>,
    onCancel: () -> Unit,
    gap: Dp = 0.dp,
) {
    if (!cancellable.value) return
    if (gap > 0.dp) Spacer(modifier = Modifier.height(gap))
    CancelButton(onCancel)
}

@Composable
internal fun CancelButton(onCancel: () -> Unit) {
    AndroidButton(kind = ButtonKind.TONAL, onClick = onCancel, modifier = Modifier.countsLayout("CancelButton")) {
        Text(stringResource(R.string.cancel))
    }
}
