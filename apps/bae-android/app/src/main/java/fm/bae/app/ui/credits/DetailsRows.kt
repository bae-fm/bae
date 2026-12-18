package fm.bae.app.ui.credits

import android.content.Context
import android.icu.text.ListFormatter
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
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
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.TextLinkStyles
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.currentLocale
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeCoveredTracks
import uniffi.bae_bridge_albums.BridgeCreditsSection
import uniffi.bae_bridge_albums.BridgeDetailsCredit
import uniffi.bae_bridge_albums.BridgeDetailsWork
import uniffi.bae_bridge_albums.BridgeNameLink
import uniffi.bae_bridge_albums.BridgeWorksHeading
import uniffi.bae_bridge_shared.BridgePersonLink
import uniffi.bae_bridge_shared.BridgeReleaseRecord

// The rows of Details and of a track's Credits, which core grouped and ordered: these draw them, a row for each of
// core's, and add no grouping or filtering.

/** What a tap on a name, a work or a catalog opens. */
class DetailsOpens(
    val person: (BridgePersonLink) -> Unit,
    val work: (String) -> Unit,
    val catalog: (BridgeReleaseRecord) -> Unit,
)

/** What a tap on a name, a work or a catalog of Details opens: [openPerson] and [openWork] push a page. */
@Composable
fun rememberDetailsOpens(
    openPerson: (BridgePersonLink) -> Unit,
    openWork: (String) -> Unit,
): DetailsOpens {
    val uriHandler = LocalUriHandler.current
    return remember(openPerson, openWork, uriHandler) {
        DetailsOpens(person = openPerson, work = openWork, catalog = { uriHandler.openUri(it.url.toString()) })
    }
}

/**
 * The tracks a row covers as the person reads them: `Track 10`, `Tracks 1 to 6`, `Tracks 1, 3, and 7`. Core gives a
 * row that covers every track no tracks at all, so a row that has them says them.
 */
fun Context.trackRunsText(tracks: BridgeCoveredTracks): String =
    when (tracks) {
        is BridgeCoveredTracks.One -> {
            getString(R.string.track_one, tracks.position)
        }

        is BridgeCoveredTracks.Runs -> {
            val parts =
                tracks.runs.map { run ->
                    if (run.count == 1u) run.first else getString(R.string.track_run_span, run.first, run.last)
                }
            getString(R.string.track_many, ListFormatter.getInstance(currentLocale()).format(parts))
        }
    }

/** A section of Details, named by its [title]: its heading over its rows. */
@Composable
internal fun DetailsSection(
    title: String,
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier = modifier.semantics { contentDescription = title }.countsLayout("DetailsSection")) {
        Text(
            text = title,
            style = ThemeText.strong.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(bottom = ThemeSpace.compact).semantics { heading() },
        )
        content()
    }
}

/**
 * A row of names: the [name] over its [role], or under it when [roleAbove], and the [tracks] it covers at the end,
 * under a hairline in a sheet. [onPage] draws the row as the album page does: no hairline, and the page's edge in
 * from each side. [indent] sets a part of a work in by its depth.
 */
@Composable
fun DetailsRow(
    name: AnnotatedString,
    role: AnnotatedString?,
    tracks: String?,
    modifier: Modifier = Modifier,
    indent: Int = 0,
    onPage: Boolean = false,
    roleAbove: Boolean = false,
) {
    // A text with a link is no stop of the reading chain. A row whose names are all linked texts and that has no
    // tracks column then has no stop to order it by, and a screen reader reads it after the rows under it, so its
    // names become one stop.
    val hasLink = { text: AnnotatedString -> text.getLinkAnnotations(0, text.length).isNotEmpty() }
    val namesHaveNoStop = hasLink(name) && role?.let(hasLink) != false
    if (!onPage) AndroidDivider()
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                // One group: a screen reader reads a row's names, then its tracks, before the next row. The tracks
                // stand beside the first line of the names, so their place on screen would put them first. The names
                // are one merged stop: a row of linked names alone, with no tracks, would have no stop to order it by,
                // and a screen reader would read it after the rows under it.
                .semantics { isTraversalGroup = true }
                .padding(
                    horizontal = if (onPage) ThemeSpace.edge else 0.dp,
                    vertical = if (onPage) ThemeSpace.compact else ThemeSpace.related,
                ),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(
            modifier =
                Modifier
                    .weight(1f)
                    .semantics(mergeDescendants = namesHaveNoStop) {
                        isTraversalGroup = true
                        traversalIndex = -1f
                    }.padding(start = ThemeSpace.edge * indent),
        ) {
            val roleLine: @Composable () -> Unit = {
                role?.let {
                    Text(text = it, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
                }
            }
            if (roleAbove) roleLine()
            Text(text = name, style = ThemeText.body.style)
            if (!roleAbove) roleLine()
        }
        tracks?.let {
            Box(modifier = Modifier.semantics(mergeDescendants = true) { traversalIndex = 1f }) {
                Text(text = it, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
    }
}

/** Links in their row's own text colour, as a track's credits draw them. A link with no styles takes Material's. */
private val ROW_COLOUR_LINKS = TextLinkStyles(style = SpanStyle())

/** A work's title, which opens the page [pageWorkId] when tapped, in [styles] when given. */
fun workTitle(
    title: String,
    pageWorkId: String,
    open: (String) -> Unit,
    styles: TextLinkStyles? = null,
): AnnotatedString =
    buildAnnotatedString {
        append(title)
        addLink(
            LinkAnnotation.Clickable(tag = pageWorkId, styles = styles, linkInteractionListener = { open(pageWorkId) }),
            0,
            title.length,
        )
    }

/** One section of credits or works, headed as core heads it, its rows as core gives them. */
@Composable
internal fun DetailsCreditsSection(
    section: BridgeCreditsSection,
    opens: DetailsOpens,
) {
    when (section) {
        is BridgeCreditsSection.Musicians -> {
            DetailsSection(
                stringResource(section.titleRes()),
                modifier = Modifier.countsLayout("DetailsCreditsSection"),
            ) {
                DetailsCredits(section.credits, opens)
            }
        }

        is BridgeCreditsSection.Works -> {
            DetailsSection(
                stringResource(section.titleRes()),
                modifier = Modifier.countsLayout("DetailsCreditsSection"),
            ) {
                DetailsWorks(section.works, opens)
            }
        }

        is BridgeCreditsSection.Production -> {
            DetailsSection(
                stringResource(section.titleRes()),
                modifier = Modifier.countsLayout("DetailsCreditsSection"),
            ) {
                DetailsCredits(section.credits, opens)
            }
        }

        is BridgeCreditsSection.Other -> {
            DetailsSection(
                stringResource(section.titleRes()),
                modifier = Modifier.countsLayout("DetailsCreditsSection"),
            ) {
                DetailsCredits(section.credits, opens)
            }
        }
    }
}

/** The words that head a section of credits or works, as core heads it. */
fun BridgeCreditsSection.titleRes(): Int =
    when (this) {
        is BridgeCreditsSection.Musicians -> {
            R.string.release_details_musicians
        }

        is BridgeCreditsSection.Works -> {
            when (heading) {
                BridgeWorksHeading.WORK -> R.string.release_details_work
                BridgeWorksHeading.WORKS -> R.string.search_section_works
            }
        }

        is BridgeCreditsSection.Production -> {
            R.string.release_details_production
        }

        is BridgeCreditsSection.Other -> {
            R.string.release_details_other
        }
    }

/** The works of a section: each title over its composers, a part set in by its depth. */
@Composable
private fun DetailsWorks(
    works: List<BridgeDetailsWork>,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    works.forEach { work ->
        DetailsRow(
            name = workTitle(work.title, work.pageWorkId, opens.work, ROW_COLOUR_LINKS),
            role = work.composers?.let { linkedNames(it.people, opens.person, ROW_COLOUR_LINKS) },
            tracks = work.tracks?.let(context::trackRunsText),
            indent = work.depth.toInt(),
        )
    }
}

/** The credit rows of one section, each its people's names over its role, with the tracks it covers at the end. */
@Composable
private fun DetailsCredits(
    credits: List<BridgeDetailsCredit>,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    credits.forEach { credit ->
        DetailsRow(
            name = linkedNames(credit.people, opens.person, ROW_COLOUR_LINKS),
            role = AnnotatedString(context.creditRoleText(credit.role)),
            tracks = credit.tracks?.let(context::trackRunsText),
        )
    }
}

/** [names] as the person's language lists them, each name opening its page with [open]. */
@Composable
fun linkedNames(
    names: List<BridgeNameLink>,
    open: (BridgePersonLink) -> Unit,
    styles: TextLinkStyles? = null,
): AnnotatedString {
    val locale = LocalContext.current.currentLocale()
    return remember(names, locale, open, styles) {
        val text = ListFormatter.getInstance(locale).format(names.map { it.name })
        buildAnnotatedString {
            append(text)
            var from = 0
            for (person in names) {
                val start = text.indexOf(person.name, from)
                check(start >= 0) { "${person.name} is not in $text, which lists it" }
                from = start + person.name.length
                addLink(
                    LinkAnnotation.Clickable(
                        tag = person.name,
                        styles = styles,
                        linkInteractionListener = { open(person.link) },
                    ),
                    start,
                    from,
                )
            }
        }
    }
}
