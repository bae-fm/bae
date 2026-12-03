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
import androidx.compose.ui.unit.Dp
import fm.bae.app.durationUnitsText
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.library.SiteLinkRow
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseHead
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogName
import uniffi.bae_bridge.bridgeCatalogSite

/**
 * The release's details under the album page's last track, across the screen's width: the release lines core
 * gives (leaving out a year that is the album's, [albumYear]), then each credits section core gives, then the
 * release's links. Every row is [ThemeSpace.edge] in, so the lines, headings and pictures share the track numbers'
 * left edge and a credit's tracks share the track lengths' right edge; a work's parts start where the track titles
 * do, [positionColumnWidth] in from the number. A section with nothing in it is left out. [catalogName],
 * [catalogSite] and [audioChannelsKey] word and mark what the bridge names; a test, which has no native library,
 * passes its own.
 */
@Composable
internal fun AndroidReleaseDetails(
    details: BridgeReleaseDetails,
    albumYear: Int?,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
    modifier: Modifier = Modifier,
    catalogName: (BridgeCatalog) -> String = ::bridgeCatalogName,
    catalogSite: (BridgeCatalog) -> BridgeLinkSite = ::bridgeCatalogSite,
    audioChannelsKey: (Long) -> String? = ::bridgeAudioChannelsKey,
) {
    val context = LocalContext.current
    Column(modifier = modifier.fillMaxWidth()) {
        ReleaseLines(details.head.lines(context, albumYear, audioChannelsKey))
        details.creditSections.forEach { section ->
            Column(modifier = Modifier.padding(top = ThemeSpace.related)) {
                CreditsSection(section, positionColumnWidth, opens)
            }
        }
        Column(modifier = Modifier.padding(top = ThemeSpace.section)) {
            details.head.catalogs.forEach { record ->
                SiteLinkRow(
                    site = catalogSite(record.catalog),
                    name = catalogName(record.catalog),
                    tag = record.url.toString(),
                    onClick = { opens.catalog(record) },
                )
            }
        }
    }
}

/**
 * The edition line (the release's own year when it is not the album's, then label and catalog number, then country),
 * the copy line and the audio line, each when stated.
 */
private fun BridgeReleaseHead.lines(
    context: Context,
    albumYear: Int?,
    audioChannelsKey: (Long) -> String?,
): List<String> {
    val separator = context.factSeparator()
    val edition =
        edition?.let {
            listOfNotNull(
                year?.takeIf { it != albumYear }?.let(context::yearText),
                listOfNotNull(it.label, it.catalogNumber)
                    .joinToString(" ") { line -> line.text(context) }
                    .ifEmpty { null },
                it.country?.text(context),
            ).joinToString(separator)
        }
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
        modifier = Modifier.padding(horizontal = ThemeSpace.edge).padding(top = ThemeSpace.section),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.line),
    ) {
        lines.forEach { Text(text = it, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary) }
    }
}
