package fm.bae.app.ui.welcome

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout

/**
 * The computer that keeps the library a code is for does not answer, and what to check there. [keepsTrying] when bae
 * goes on by itself, as a join does.
 */
@Composable
internal fun KeepingComputerAway(
    keepsTrying: Boolean,
    modifier: Modifier = Modifier,
) {
    val check = stringResource(R.string.keeping_computer_no_answer_advice)
    val trying = if (keepsTrying) stringResource(R.string.keeping_computer_bae_keeps_trying) else null
    AndroidNotice(
        title = stringResource(R.string.keeping_computer_no_answer),
        advice = listOfNotNull(check, trying).joinToString(" "),
        error = null,
        tone = StatusTone.WARNING,
        look = NoticeLook.QUIET,
        modifier = modifier.countsLayout("KeepingComputerAway"),
    )
}

/** The notice while [step]'s call goes on trying to reach the computer; only this runs when that changes. */
@Composable
internal fun KeepingComputerAwayWhileTrying(step: OnboardingStep.Running) {
    if (step.unanswered.value) {
        KeepingComputerAway(keepsTrying = true, modifier = Modifier.countsLayout("KeepingComputerAwayWhileTrying"))
    }
}
