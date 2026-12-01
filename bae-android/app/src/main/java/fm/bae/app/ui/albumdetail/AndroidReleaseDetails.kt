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
import fm.bae.app.creditLineText
import fm.bae.app.durationUnitsText
import fm.bae.app.fileKindText
import fm.bae.app.formatFileSize
import fm.bae.app.requireDisplayableByteCount
import fm.bae.app.text
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseFact
import uniffi.bae_bridge.BridgeReleaseSection
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogName

/**
 * An album's Details, under the page's bar: the album's title with its artist under it, then each section core
 * gives, one under another in core's order. [catalogName] and [audioChannelsKey] word what the bridge names; a test,
 * which has no native library, passes its own.
 */
@Composable
internal fun AndroidReleaseDetails(
    details: BridgeReleaseDetails,
    opens: DetailsOpens,
    catalogName: (BridgeCatalog) -> String = ::bridgeCatalogName,
    audioChannelsKey: (Long) -> String? = ::bridgeAudioChannelsKey,
) {
    Column(
        modifier =
            Modifier
                .fillMaxSize()
                .verticalScroll(rememberScrollState())
                .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, bottom = ThemeSpace.section),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.section),
    ) {
        Column {
            Text(text = details.title, style = ThemeText.hero.style)
            Text(
                text = LocalContext.current.creditLineText(details.artistLine),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.onSurfaceVariant,
            )
        }
        details.releaseSections.forEach { ReleaseSection(it, opens, catalogName, audioChannelsKey) }
        details.creditSections.forEach { DetailsCreditsSection(it, opens) }
    }
}

/** One section of the release itself: its facts, its catalogs or its files. */
@Composable
private fun ReleaseSection(
    section: BridgeReleaseSection,
    opens: DetailsOpens,
    catalogName: (BridgeCatalog) -> String,
    audioChannelsKey: (Long) -> String?,
) {
    val context = LocalContext.current
    when (section) {
        is BridgeReleaseSection.Release -> {
            DetailsSection(stringResource(R.string.release_details_release)) {
                section.facts.forEach { fact ->
                    val (label, value) = fact.labelAndValue(context, audioChannelsKey)
                    DetailsFactRow(context.getString(label), value)
                }
            }
        }

        is BridgeReleaseSection.Catalogs -> {
            DetailsSection(stringResource(R.string.release_details_catalogs)) {
                section.records.forEach { record ->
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

        is BridgeReleaseSection.Files -> {
            DetailsSection(stringResource(R.string.album_files)) {
                section.files.forEach { file ->
                    DetailsRow(
                        name = AnnotatedString(file.name),
                        role = AnnotatedString(context.fileKindText(file.kind)),
                        tracks = context.formatFileSize(file.fileSize.requireDisplayableByteCount()),
                    )
                }
            }
        }
    }
}

/** The label's string and the value's words of one fact of the release. */
private fun BridgeReleaseFact.labelAndValue(
    context: Context,
    audioChannelsKey: (Long) -> String?,
): Pair<Int, String> =
    when (this) {
        is BridgeReleaseFact.Label -> R.string.release_fact_label to line.text(context)
        is BridgeReleaseFact.CatalogNumber -> R.string.release_fact_catalog_number to line.text(context)
        is BridgeReleaseFact.Country -> R.string.release_fact_country to line.text(context)
        is BridgeReleaseFact.Released -> R.string.release_fact_released to context.yearText(year)
        is BridgeReleaseFact.Medium -> R.string.release_fact_medium to line.text(context)
        is BridgeReleaseFact.Length -> R.string.release_fact_length to context.durationUnitsText(duration)
        is BridgeReleaseFact.Audio -> R.string.release_fact_audio to audio.text(context, audioChannelsKey)
    }
