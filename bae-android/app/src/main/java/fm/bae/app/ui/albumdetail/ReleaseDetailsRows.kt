package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.credits.DetailsRow
import fm.bae.app.ui.credits.linkedNames
import fm.bae.app.ui.credits.titleRes
import fm.bae.app.ui.credits.trackRunsText
import fm.bae.app.ui.credits.workTitle
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsCredit
import uniffi.bae_bridge_albums.BridgeDetailsWork

// The credit rows of the release's details on the album page: each row core gives, as the board draws it.

@Composable
internal fun CreditsSection(
    section: BridgeCreditsSection,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
) {
    val title = stringResource(section.titleRes())
    // A region named by its heading, as a screen reader finds each section of the details.
    Column(modifier = Modifier.semantics { contentDescription = title }.countsLayout("CreditsSection")) {
        AndroidSearchSection(title)
        when (section) {
            is BridgeCreditsSection.Musicians -> section.credits.forEach { MusicianRow(it, opens) }
            is BridgeCreditsSection.Works -> section.works.forEach { WorkRow(it, positionColumnWidth, opens) }
            is BridgeCreditsSection.Production -> section.credits.forEach { RoleRow(it, opens) }
            is BridgeCreditsSection.Other -> section.credits.forEach { RoleRow(it, opens) }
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
        art = credit.picture,
        missing = credit.picture == null,
        round = true,
        accent = true,
        modifier = Modifier.countsLayout("MusicianRow"),
    )
}

/** A Production or Other credit: the role in grey over the name in the accent, the tracks at the end. */
@Composable
private fun RoleRow(
    credit: BridgeDetailsCredit,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    DetailsRow(
        name = linkedNames(credit.people, opens.person, accentLinks()),
        role = AnnotatedString(context.creditRoleText(credit.role)),
        tracks = credit.tracks?.let(context::trackRunsText),
        onPage = true,
        roleAbove = true,
        modifier = Modifier.countsLayout("RoleRow"),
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
    val writers = work.composers?.let { linkedNames(it.people, opens.person, accentLinks()) }
    DetailsRow(
        name = workTitle(work.title, work.pageWorkId, opens.work, accentLinks()),
        role = writers?.let { byWriters(stringResource(R.string.work_by, WRITERS_MARK), it) },
        tracks = work.tracks?.let(context::trackRunsText),
        modifier = Modifier.padding(start = positionColumnWidth * work.depth.toInt()).countsLayout("WorkRow"),
        onPage = true,
    )
}

/** Stands in the "by" string where the writers' names go. */
private const val WRITERS_MARK = "\u0001"

/** The [template] with the [writers], links and all, where it has [WRITERS_MARK]. */
private fun byWriters(
    template: String,
    writers: AnnotatedString,
): AnnotatedString =
    buildAnnotatedString {
        val parts = template.split(WRITERS_MARK, limit = 2)
        append(parts[0])
        append(writers)
        append(parts[1])
    }
