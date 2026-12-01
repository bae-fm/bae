package fm.bae.app.ui.albumdetail

import android.content.Context
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.AnnotatedString
import fm.bae.app.R
import fm.bae.app.coreString
import fm.bae.app.creditLineText
import fm.bae.app.durationUnitsText
import fm.bae.app.factLine
import fm.bae.app.factsLine
import fm.bae.app.fileKindText
import fm.bae.app.formatFileSize
import fm.bae.app.requireDisplayableByteCount
import fm.bae.app.text
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeAlbum
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogName

/**
 * An album's Details, under the page's bar: the album's title with its artist under it, then the release's facts,
 * its catalogs and its files, then its credits, one section under another and each in the order core gives it. A
 * section with nothing in it is left out. [catalogName] and [audioChannelsKey] word what the bridge names; a test,
 * which has no native library, passes its own.
 */
@Composable
internal fun AndroidReleaseDetails(
    album: BridgeAlbum,
    details: BridgeReleaseDetails,
    opens: DetailsOpens,
    catalogName: (BridgeCatalog) -> String = ::bridgeCatalogName,
    audioChannelsKey: (Long) -> String? = ::bridgeAudioChannelsKey,
) {
    val context = LocalContext.current
    Column(
        modifier =
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = ThemeSpace.section),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        Column {
            Text(text = album.title, style = ThemeText.hero.style)
            Text(
                text = context.creditLineText(album.artistLine),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        ReleaseFactsSections(album, details, opens, catalogName, audioChannelsKey)
        ReleaseCreditSections(details, opens)
    }
}

/** The release's facts, its catalogs and its files, each section left out when it has no row. */
@Composable
private fun ReleaseFactsSections(
    album: BridgeAlbum,
    details: BridgeReleaseDetails,
    opens: DetailsOpens,
    catalogName: (BridgeCatalog) -> String,
    audioChannelsKey: (Long) -> String?,
) {
    val context = LocalContext.current
    val facts = releaseFacts(context, album, details, audioChannelsKey)
    if (facts.isNotEmpty()) {
        DetailsSection(stringResource(R.string.release_details_release)) {
            facts.forEach { (label, value) -> DetailsFactRow(label, value) }
        }
    }
    if (details.records.isNotEmpty()) {
        DetailsSection(stringResource(R.string.release_details_catalogs)) {
            details.records.forEach { record ->
                AndroidDivider()
                Text(
                    text = stringResource(R.string.release_open_catalog, catalogName(record.catalog)),
                    style = ThemeText.body.style,
                    modifier =
                        Modifier
                            .fillMaxWidth()
                            .clickable(role = Role.Button) { opens.catalog(record) }
                            .padding(vertical = ThemeSpace.related),
                )
            }
        }
    }
    if (details.otherFiles.isNotEmpty()) {
        DetailsSection(stringResource(R.string.album_files)) {
            details.otherFiles.forEach { file ->
                DetailsRow(
                    name = AnnotatedString(file.name),
                    role = AnnotatedString(context.fileKindText(file.kind)),
                    tracks = context.formatFileSize(file.fileSize.requireDisplayableByteCount()),
                )
            }
        }
    }
}

/** The release's credits: Musicians, Works, Production and Other, each left out when it has no row. */
@Composable
private fun ReleaseCreditSections(
    details: BridgeReleaseDetails,
    opens: DetailsOpens,
) {
    if (details.musicians.isNotEmpty()) {
        DetailsSection(stringResource(R.string.release_details_musicians)) {
            DetailsCredits(details.musicians, opens, showsTracks = true)
        }
    }
    if (details.works.isNotEmpty()) {
        DetailsSection(stringResource(R.string.search_section_works)) { DetailsWorks(details.works, opens) }
    }
    if (details.production.isNotEmpty()) {
        DetailsSection(stringResource(R.string.release_details_production)) {
            DetailsCredits(details.production, opens, showsTracks = true)
        }
    }
    if (details.other.isNotEmpty()) {
        DetailsSection(stringResource(R.string.release_details_other)) {
            DetailsCredits(details.other, opens, showsTracks = true)
        }
    }
}

/** The release's facts as label and value, in Details' order; a fact with no value is left out. */
private fun releaseFacts(
    context: Context,
    album: BridgeAlbum,
    details: BridgeReleaseDetails,
    audioChannelsKey: (Long) -> String?,
): List<Pair<String, String>> {
    val within = context.coreString("core.label.list_separator")
    val facts =
        listOf(
            context.getString(R.string.release_fact_label) to details.labels.flatMap { it.names }.joinToString(within),
            context.getString(R.string.release_fact_catalog_number) to
                details.labels.flatMap { it.catalogNumbers }.joinToString(within),
            context.getString(R.string.release_fact_country) to factLine(context, details.areaTerms),
            context.getString(R.string.release_fact_released) to
                (details.distinctYear ?: album.year)?.let(context::yearText).orEmpty(),
            context.getString(R.string.release_fact_medium) to
                context.factsLine(
                    listOf(factLine(context, details.mediaTerms), factLine(context, details.pressingDetails)),
                ),
            context.getString(R.string.release_fact_length) to context.durationUnitsText(details.totalDuration),
            context.getString(R.string.release_fact_audio) to
                details.sourceAudio?.text(context, audioChannelsKey).orEmpty(),
        )
    return facts.filter { (_, value) -> value.isNotEmpty() }
}
