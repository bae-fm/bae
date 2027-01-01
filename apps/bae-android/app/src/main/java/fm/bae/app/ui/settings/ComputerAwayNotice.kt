package fm.bae.app.ui.settings

import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.StatusTone
import fm.bae.app.ui.work.countsLayout

/**
 * Under the code for a new device, while the computer that keeps the library does not answer: the code is good, and
 * works once the computer does. [computer] reads the computer's name here, null while it answers.
 */
@Composable
internal fun ComputerAwayNotice(computer: () -> String?) {
    val away = computer() ?: return
    AndroidNotice(
        title = stringResource(R.string.computer_no_answer, away),
        advice = stringResource(R.string.computer_no_answer_new_device),
        error = null,
        tone = StatusTone.WARNING,
        look = NoticeLook.QUIET,
        modifier = Modifier.countsLayout("ComputerAwayNotice"),
    )
}

/** The name of the computer that keeps the library, while sync waits because it does not answer. */
@Composable
internal fun SyncStatusStore.computerAway(): State<String?> {
    val line = line.collectAsState()
    return remember(line) { derivedStateOf { line.value.computerAway } }
}
