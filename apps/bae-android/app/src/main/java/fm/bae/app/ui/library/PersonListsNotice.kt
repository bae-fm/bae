package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidProgressRing
import fm.bae.app.ui.components.RingShare
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeListsNotice

/** The line above the sections, while what the catalogs list for the person is not saved whole. */
@Composable
internal fun ShownListsNotice(notice: State<BridgeListsNotice?>) {
    val shown = notice.value ?: return
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, top = ThemeSpace.edge)
                .countsLayout("ShownListsNotice"),
    ) {
        when (shown) {
            is BridgeListsNotice.Fetching -> ListsFetching(shown.share)
            BridgeListsNotice.Unreachable -> ListsLine(stringResource(R.string.person_lists_unreachable))
            BridgeListsNotice.NoRecord -> ListsLine(stringResource(R.string.person_lists_no_record))
        }
    }
}

/** The line while bae fetches the lists: a ring that fills as far as [share], beside the words. */
@Composable
private fun ListsFetching(share: Double?) {
    Row(
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
        modifier = Modifier.countsLayout("ListsFetching"),
    ) {
        AndroidProgressRing(share?.let { RingShare.Fixed(it) } ?: RingShare.Turning)
        Text(
            text = stringResource(R.string.person_lists_fetching),
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
        )
    }
}

/** A line that says why the lists stay short, in the detail style. */
@Composable
private fun ListsLine(words: String) {
    Text(
        text = words,
        style = ThemeText.detail.style,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = Modifier.countsLayout("ListsLine"),
    )
}
