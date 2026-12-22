package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.FlowRow
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.clearAndSetSemantics
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeRadius
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.openInBrowser
import fm.bae.app.ui.components.wholeLink
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeLinkedRecord
import uniffi.bae_bridge_shared.BridgeLookupCatalog

/** The catalog records the person links, each a chip that opens its catalog page, and why a wrong link stays. */
@Composable
fun AndroidLinkedRecords(
    records: List<BridgeLinkedRecord>,
    unlinked: List<BridgeLookupCatalog>,
    onLink: (BridgeLookupCatalog) -> Unit,
) {
    val context = LocalContext.current
    var openFailure by remember { mutableStateOf<DisplayError?>(null) }
    Column(
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        modifier = Modifier.countsLayout("AndroidLinkedRecords"),
    ) {
        FlowRow(
            horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
            verticalArrangement = Arrangement.spacedBy(ThemeSpace.related),
        ) {
            records.forEach { record ->
                LinkedRecordChip(record, onOpen = {
                    openFailure =
                        openInBrowser(context, record.url, R.string.link_no_app)
                })
            }
            unlinked.forEach { catalog ->
                Text(
                    text = stringResource(R.string.person_edit_link_catalog, catalog.catalogName()),
                    style = ThemeText.body.style,
                    color = MaterialTheme.colorScheme.primary,
                    modifier =
                        Modifier
                            .align(
                                Alignment.CenterVertically,
                            ).clickable(role = Role.Button) { onLink(catalog) },
                )
            }
        }
        openFailure?.let { AndroidNotice(it) }
        Text(
            text = stringResource(R.string.person_edit_link_fix),
            style = ThemeText.detail.style,
            color = BaeTheme.colors.textTertiary,
        )
    }
}

/** A linked record's chip: its catalog's name and its number on one baseline, a link to its catalog page. */
@Composable
private fun LinkedRecordChip(
    record: BridgeLinkedRecord,
    onOpen: () -> Unit,
) {
    Row(
        modifier =
            Modifier
                .clip(RoundedCornerShape(ThemeRadius.chip))
                .background(BaeTheme.surfaces.well)
                .clickable(onClick = onOpen)
                .wholeLink()
                .padding(
                    start = ThemeSpace.fieldInset,
                    end = ThemeSpace.related,
                    top = ThemeSpace.compact,
                    bottom = ThemeSpace.compact,
                ).countsLayout("LinkedRecordChip"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.compact),
    ) {
        Text(
            text = record.catalog.catalogName(),
            style = ThemeText.heading.style,
            modifier = Modifier.alignByBaseline(),
        )
        Text(
            text = record.recordId,
            style = ThemeText.detail.style,
            color = BaeTheme.colors.textTertiary,
            modifier = Modifier.alignByBaseline(),
        )
        // The arrow only marks the chip as a link, so a screen reader skips it.
        Text(
            text = "↗",
            style = ThemeText.detail.style,
            color = BaeTheme.colors.textTertiary,
            modifier = Modifier.alignByBaseline().clearAndSetSemantics {},
        )
    }
}

/** A catalog's name. */
@Composable
internal fun BridgeLookupCatalog.catalogName(): String =
    stringResource(
        when (this) {
            BridgeLookupCatalog.MUSIC_BRAINZ -> R.string.site_musicbrainz
            BridgeLookupCatalog.DISCOGS -> R.string.site_discogs
        },
    )
