package fm.bae.app.ui.albumdetail

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.durationUnitsText
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.SiteLinkRow
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseHead
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogSite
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
        val linksLabel = stringResource(R.string.person_links)
        Column(
            modifier = Modifier.padding(top = ThemeSpace.section).semantics { contentDescription = linksLabel },
        ) {
            details.head.catalogs.forEach { record ->
                SiteLinkRow(
                    site = wording.catalogSite(record.catalog),
                    name = wording.catalogName(record.catalog),
                    tag = record.url.toString(),
                    onClick = { opens.catalog(record) },
                )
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
    val edition =
        listOfNotNull(
            editionYear?.let(context::yearText),
            listOfNotNull(edition?.label, edition?.catalogNumber)
                .joinToString(" ") { line -> line.text(context) }
                .ifEmpty { null },
            edition?.country?.text(context),
        ).joinToString(separator)
    val copy =
        copy?.let {
            listOfNotNull(it.medium?.text(context), it.length?.let(context::durationUnitsText)).joinToString(separator)
        }
    return listOfNotNull(edition, copy, audio?.text(context, audioChannelsKey)).filter { it.isNotEmpty() }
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
        lines.forEach { Text(text = it, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary) }
    }
}
