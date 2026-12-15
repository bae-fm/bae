package fm.bae.app.ui.downloads

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.countText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidSegmentedControl
import fm.bae.app.ui.work.countsLayout
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext

/** Sets how many files a pin fetches at once, reporting a failure to the person. */
fun setDownloadConcurrency(
    session: OpenLibrary,
    option: UInt,
) {
    session.messages.perform("set download concurrency") {
        withContext(Dispatchers.IO) { session.appHandle.settingsArea.setMaxConcurrentDownloads(option) }
    }
}

/** Shows the concurrency picker under a heading that TalkBack reads. The picker offers 1 up to [limit], selects
 *  [value] and passes each tap to [onSelect]. */
@Composable
fun AndroidPinsAtOnce(
    value: UInt,
    limit: UInt,
    onSelect: (UInt) -> Unit,
) {
    val options = (1u..limit).toList()
    val context = LocalContext.current
    Column(
        modifier =
            Modifier
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                .countsLayout("AndroidPinsAtOnce"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
    ) {
        Text(
            text = stringResource(R.string.pins_at_once),
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurface,
        )
        AndroidSegmentedControl(
            options = options.map { context.countText(it) },
            selected = options.indexOf(value),
            onSelect = { onSelect(options[it]) },
        )
    }
}

/** Reads the saved concurrency and its limit where the picker shows them, so that only the picker runs when either
 *  changes. */
@Composable
fun AndroidPinsAtOnceContainer(
    value: State<UInt>,
    limit: State<UInt>,
    onSelect: (UInt) -> Unit,
) {
    AndroidPinsAtOnce(value = value.value, limit = limit.value, onSelect = onSelect)
}
