package fm.bae.app.ui.albumdetail

import android.content.Context
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.durationUnitsText
import fm.bae.app.factSeparator
import fm.bae.app.text
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.library.AndroidSearchSection
import fm.bae.app.ui.library.SiteLinkRow
import uniffi.bae_bridge.BridgeCatalog
import uniffi.bae_bridge.BridgeCreditsSection
import uniffi.bae_bridge.BridgeDetailsCredit
import uniffi.bae_bridge.BridgeDetailsWork
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleaseHead
import uniffi.bae_bridge.BridgeWorksHeading
import uniffi.bae_bridge.bridgeAudioChannelsKey
import uniffi.bae_bridge.bridgeCatalogName

/**
 * The release's details under the album page's last track, across the screen's width: the release lines core
 * gives, then each credits section core gives, then the release's links. Every row is [ThemeSpace.edge] in, so the
 * lines, headings and pictures share the track numbers' left edge and a credit's tracks share the track lengths'
 * right edge; a work's parts start where the track titles do, [positionColumnWidth] in from the number. A section
 * with nothing in it is left out. [catalogName] and [audioChannelsKey] word what the bridge names; a test, which has
 * no native library, passes its own.
 */
@Composable
internal fun AndroidReleaseDetails(
    details: BridgeReleaseDetails,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
    modifier: Modifier = Modifier,
    catalogName: (BridgeCatalog) -> String = ::bridgeCatalogName,
    audioChannelsKey: (Long) -> String? = ::bridgeAudioChannelsKey,
) {
    val context = LocalContext.current
    Column(modifier = modifier.fillMaxWidth().padding(bottom = ThemeSpace.section)) {
        ReleaseLines(details.head.lines(context, audioChannelsKey))
        details.creditSections.forEach { section ->
            Column(modifier = Modifier.padding(top = ThemeSpace.related)) {
                CreditsSection(section, positionColumnWidth, opens)
            }
        }
        if (details.head.catalogs.isNotEmpty()) {
            Column(modifier = Modifier.padding(top = ThemeSpace.section)) {
                details.head.catalogs.forEach { record ->
                    val name = catalogName(record.catalog)
                    SiteLinkRow(
                        site = record.catalog.site(),
                        name = name,
                        tag = record.url.toString(),
                        onClick = { opens.catalog(record) },
                    )
                }
            }
        }
    }
}

/** The mark a catalog's link draws: its own where the site has one, else the plain website's. */
private fun BridgeCatalog.site(): BridgeLinkSite =
    when (this) {
        BridgeCatalog.MUSIC_BRAINZ -> BridgeLinkSite.MUSIC_BRAINZ
        BridgeCatalog.DISCOGS -> BridgeLinkSite.DISCOGS
        BridgeCatalog.ALL_MUSIC -> BridgeLinkSite.ALL_MUSIC
        BridgeCatalog.BANDCAMP -> BridgeLinkSite.BANDCAMP
        else -> BridgeLinkSite.WEBSITE
    }

/** The edition line (label and catalog number, then country), the copy line and the audio line, each when stated. */
private fun BridgeReleaseHead.lines(
    context: Context,
    audioChannelsKey: (Long) -> String?,
): List<String> {
    val separator = context.factSeparator()
    val edition =
        edition?.let {
            listOfNotNull(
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

@Composable
private fun CreditsSection(
    section: BridgeCreditsSection,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
) {
    when (section) {
        is BridgeCreditsSection.Musicians -> {
            AndroidSearchSection(stringResource(R.string.release_details_musicians))
            section.credits.forEach { MusicianRow(it, opens) }
        }

        is BridgeCreditsSection.Works -> {
            val heading =
                when (section.heading) {
                    BridgeWorksHeading.WORK -> R.string.release_details_work
                    BridgeWorksHeading.WORKS -> R.string.search_section_works
                }
            AndroidSearchSection(stringResource(heading))
            section.works.forEach { WorkRow(it, positionColumnWidth, opens) }
        }

        is BridgeCreditsSection.Production -> {
            AndroidSearchSection(stringResource(R.string.release_details_production))
            section.credits.forEach { RoleRow(it, opens) }
        }

        is BridgeCreditsSection.Other -> {
            AndroidSearchSection(stringResource(R.string.release_details_other))
            section.credits.forEach { RoleRow(it, opens) }
        }
    }
}

@Composable
private fun accentLinks(): TextLinkStyles {
    val accent = MaterialTheme.colorScheme.primary
    return remember(accent) { TextLinkStyles(style = SpanStyle(color = accent)) }
}

/** A musician: the person's round picture, their name in the accent over the instrument, the tracks at the end. */
@Composable
private fun MusicianRow(
    credit: BridgeDetailsCredit,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    AndroidLibraryRow(
        title = linkedNames(credit.people, opens.person, accentLinks()),
        subtitle = context.creditRoleText(credit.role),
        trailing = credit.tracks?.let(context::trackRunsText),
        missing = true,
        round = true,
        accent = true,
    )
}

/** A Production or Other credit: the role in grey over the name in the accent, the tracks at the end. */
@Composable
private fun RoleRow(
    credit: BridgeDetailsCredit,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    CreditLine(
        top = AnnotatedString(context.creditRoleText(credit.role)),
        bottom = linkedNames(credit.people, opens.person, accentLinks()),
        tracks = credit.tracks?.let(context::trackRunsText),
        topIsSecondary = true,
    )
}

/** A work: its title in the accent over "by" and its writers, a part set in to where track titles start. */
@Composable
private fun WorkRow(
    work: BridgeDetailsWork,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    val by = stringResource(R.string.work_by)
    val writers = work.composers?.let { linkedNames(it.people, opens.person, accentLinks()) }
    CreditLine(
        top = workTitle(work.title, work.workId, opens.work, accentLinks()),
        bottom =
            writers?.let {
                buildAnnotatedString {
                    append("$by ")
                    append(it)
                }
            },
        tracks = work.tracks?.let(context::trackRunsText),
        topIsSecondary = false,
        modifier = Modifier.padding(start = positionColumnWidth * work.depth.toInt()),
    )
}

/** Two lines of names at the start of a row and the tracks it covers at the end. */
@Composable
private fun CreditLine(
    top: AnnotatedString,
    bottom: AnnotatedString?,
    tracks: String?,
    topIsSecondary: Boolean,
    modifier: Modifier = Modifier,
) {
    val grey = MaterialTheme.colorScheme.onSurfaceVariant
    Row(
        modifier = modifier.fillMaxWidth().padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.compact),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f)) {
            if (topIsSecondary) {
                Text(text = top, style = ThemeText.detail.style, color = grey)
                bottom?.let { Text(text = it, style = ThemeText.body.style) }
            } else {
                Text(text = top, style = ThemeText.body.style)
                bottom?.let { Text(text = it, style = ThemeText.detail.style, color = grey) }
            }
        }
        tracks?.let { Text(text = it, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary) }
    }
}
