package fm.bae.app.ui.components

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import fm.bae.app.ScreenFailure
import fm.bae.app.coreString
import fm.bae.app.ui.work.countsLayout

/**
 * A failure as a screen shows it: what failed, the line that says what is wrong when the step has one, and the
 * error behind Details, drawn in [look]. [action] is the screen's fix, when it has one.
 */
@Composable
fun ScreenFailureNotice(
    failure: ScreenFailure,
    modifier: Modifier = Modifier,
    action: ErrorAction? = null,
    look: NoticeLook = NoticeLook.FILLED,
) {
    val context = LocalContext.current
    AndroidNotice(
        title = context.coreString(failure.step.titleKey),
        advice = failure.step.lineKey?.let(context::coreString),
        error = failure.error,
        modifier = modifier.countsLayout("ScreenFailureNotice"),
        action = action,
        look = look,
    )
}
