package fm.bae.app.ui.downloads

import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidTopBar
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.work.countsLayout

/** The Pinning screen's top bar: back, Retry for the failed pins, and Pause or Resume for the queue. */
@Composable
fun AndroidPinningBar(
    paused: State<Boolean>,
    hasDownloads: State<Boolean>,
    hasFailures: State<Boolean>,
    onBack: () -> Unit,
    onPauseToggle: () -> Unit,
    onRetry: () -> Unit,
) {
    AndroidTopBar(
        onBack = onBack,
        title = stringResource(R.string.pinning),
        modifier = Modifier.countsLayout("AndroidPinningBar"),
    ) {
        AndroidButton(kind = ButtonKind.TEXT, onClick = onRetry, enabled = hasFailures.value) {
            Text(stringResource(R.string.retry))
        }
        AndroidButton(kind = ButtonKind.TEXT, onClick = onPauseToggle, enabled = hasDownloads.value) {
            Text(stringResource(if (paused.value) R.string.resume else R.string.pause))
        }
    }
}
