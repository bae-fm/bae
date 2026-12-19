package fm.bae.app.ui.albumdetail

import android.content.Context
import android.net.Uri
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.durationUnitsText
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.SiteLinkRow
import fm.bae.app.ui.components.openInBrowser
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogSite
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseHead
import uniffi.bae_bridge_shared.BridgeCatalog
import uniffi.bae_bridge_shared.BridgeLinkSite
import uniffi.bae_bridge_shared.bridgeCatalogName

/**
 * What the bridge names for Details: a catalog's name and mark and an audio channel count's words. A test, which has
 * no native library, passes its own.
 */
class DetailsWording(
    val catalogName: (BridgeCatalog) -> String,
    val catalogSite: (BridgeCatalog) -> BridgeLinkSite,
    val audioChannelsKey: (Long) -> String?,
) {
    companion object {
        val Bridge = DetailsWording(::bridgeCatalogName, ::bridgeCatalogSite, ::bridgeAudioChannelsKey)
    }
}

/**
 * The release's details under the album page's last track, across the screen's width: the release lines core
 * gives, then each credits section core gives, then the release's links. Every row is [ThemeSpace.edge] in, so
 * the lines, headings and pictures share the track numbers' left edge and a credit's tracks share the track
 * lengths' right edge; a work's parts start where the track titles do, [positionColumnWidth] in from the number.
 * A section with nothing in it is left out. [wording] names what the bridge names.
 */
@Composable
fun AndroidReleaseDetails(
    details: BridgeReleaseDetails,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
    modifier: Modifier = Modifier,
    wording: DetailsWording = DetailsWording.Bridge,
) {
    val context = LocalContext.current
    Column(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(bottom = ThemeSpace.section)
                .countsLayout("AndroidReleaseDetails"),
    ) {
        ReleaseLines(details.head.lines(context, wording.audioChannelsKey))
        details.creditSections.forEach { section ->
            Column(modifier = Modifier.padding(top = ThemeSpace.related)) {
                CreditsSection(section, positionColumnWidth, opens)
            }
        }
        details.head.catalogs?.let { records ->
            val linksLabel = stringResource(R.string.person_links)
            // The address of the link that no app opened, with the notice that says so.
            var openFailure by remember(records) { mutableStateOf<Pair<Uri, DisplayError>?>(null) }
            Column(
                // The space above the links is inside the group, as the boards draw it.
                modifier = Modifier.semantics { contentDescription = linksLabel }.padding(top = ThemeSpace.section),
            ) {
                records.forEach { record ->
                    SiteLinkRow(
                        site = wording.catalogSite(record.catalog),
                        name = wording.catalogName(record.catalog),
                        failure = openFailure?.takeIf { it.first == record.url }?.second,
                        onClick = {
                            openFailure =
                                openInBrowser(context, record.url.toString(), R.string.link_no_app)
                                    ?.let { record.url to it }
                        },
                    )
                }
            }
        }
    }
}

/**
 * The edition line (the year core gives, then label and catalog number, then country),
 * the copy line and the audio line, each when stated.
 */
private fun BridgeReleaseHead.lines(
    context: Context,
    audioChannelsKey: (Long) -> String?,
): List<String> {
    val separator = context.factSeparator()
    val copy =
        copy?.let {
            listOfNotNull(it.medium?.text(context), it.length?.let(context::durationUnitsText)).joinToString(separator)
        }
    return listOfNotNull(phoneEdition?.text(context), copy, audio?.text(context, audioChannelsKey))
}

@Composable
private fun ReleaseLines(lines: List<String>) {
    if (lines.isEmpty()) return
    Column(
        modifier =
            Modifier
                .padding(horizontal = ThemeSpace.edge)
                .padding(top = ThemeSpace.section)
                .countsLayout("ReleaseLines"),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.line),
    ) {
        val color = MaterialTheme.colorScheme.onSurfaceVariant
        lines.forEach { Text(text = it, style = ThemeText.detail.style, color = color) }
    }
}
