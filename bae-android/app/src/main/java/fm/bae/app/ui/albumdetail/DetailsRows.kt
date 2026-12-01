package fm.bae.app.ui.albumdetail

import android.content.Context
import android.icu.text.ListFormatter
import androidx.compose.foundation.layout.Arrangement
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
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.heading
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextAlign
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.currentLocale
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDivider
import uniffi.bae_bridge.BridgeDetailsCredit
import uniffi.bae_bridge.BridgeDetailsWork
import uniffi.bae_bridge.BridgeNameLink
import uniffi.bae_bridge.BridgePersonLink
import uniffi.bae_bridge.BridgeReleaseRecord
import uniffi.bae_bridge.BridgeTrackRun

// The rows of Details and of a track's Credits, which core grouped and ordered: these draw them, a row for each of
// core's, and add no grouping or filtering.

/** What a tap on a name, a work or a catalog opens. */
internal class DetailsOpens(
    val person: (BridgePersonLink) -> Unit,
    val work: (String) -> Unit,
    val catalog: (BridgeReleaseRecord) -> Unit,
)

/**
 * The tracks a row covers as the person reads them: `Track 10`, `Tracks 1 to 6`, `Tracks 1, 3 and 7`. Null for a
 * row that covers every track, which core gives with no runs.
 */
internal fun Context.trackRunsText(runs: List<BridgeTrackRun>): String? {
    val parts =
        runs.map { run ->
            if (run.count == 1u) run.first else getString(R.string.track_run_span, run.first, run.last)
        }
    return when {
        runs.isEmpty() -> null
        runs.size == 1 && runs[0].count == 1u -> getString(R.string.track_one, runs[0].first)
        else -> getString(R.string.track_many, ListFormatter.getInstance(currentLocale()).format(parts))
    }
}

/** A section of Details, named by its [title]: its heading over its rows. */
@Composable
internal fun DetailsSection(
    title: String,
    content: @Composable ColumnScope.() -> Unit,
) {
    Column(modifier = Modifier.semantics { contentDescription = title }) {
        Text(
            text = title,
            style = ThemeText.strong.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            modifier = Modifier.padding(bottom = ThemeSpace.compact).semantics { heading() },
        )
        content()
    }
}

/** One fact of the release: its [label] at the start and its [value] at the end, under a hairline. */
@Composable
internal fun DetailsFactRow(
    label: String,
    value: String,
) {
    AndroidDivider()
    Row(
        modifier = Modifier.fillMaxWidth().padding(vertical = ThemeSpace.related),
        horizontalArrangement = Arrangement.SpaceBetween,
    ) {
        Text(text = label, style = ThemeText.body.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
        Text(
            text = value,
            style = ThemeText.body.style,
            textAlign = TextAlign.End,
            modifier = Modifier.weight(1f).padding(start = ThemeSpace.group),
        )
    }
}

/**
 * A row of names under a hairline: the [name] over its [role], and the [tracks] it covers at the end. [indent] sets a
 * part of a work in by its depth.
 */
@Composable
internal fun DetailsRow(
    name: AnnotatedString,
    role: AnnotatedString?,
    tracks: String?,
    modifier: Modifier = Modifier,
    indent: Int = 0,
) {
    AndroidDivider()
    Row(
        modifier = modifier.fillMaxWidth().padding(vertical = ThemeSpace.related),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(modifier = Modifier.weight(1f).padding(start = ThemeSpace.edge * indent)) {
            Text(text = name, style = ThemeText.body.style)
            role?.let {
                Text(text = it, style = ThemeText.detail.style, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        tracks?.let {
            Text(text = it, style = ThemeText.detail.style, color = BaeTheme.colors.textTertiary)
        }
    }
}

/** A work's title, which opens its page when tapped. */
internal fun workTitle(
    title: String,
    workId: String,
    open: (String) -> Unit,
): AnnotatedString =
    buildAnnotatedString {
        append(title)
        addLink(LinkAnnotation.Clickable(tag = workId, linkInteractionListener = { open(workId) }), 0, title.length)
    }

/** The works of Details or of a track's Credits: each title over its composers, a part set in by its depth. */
@Composable
internal fun DetailsWorks(
    works: List<BridgeDetailsWork>,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    works.forEach { work ->
        DetailsRow(
            name = workTitle(work.title, work.workId, opens.work),
            role = linkedNames(work.composers, opens.person).takeIf { work.composers.isNotEmpty() },
            tracks = context.trackRunsText(work.tracks),
            indent = work.depth.toInt(),
        )
    }
}

/** The credit rows of one section, each its people's names over its role, with the tracks it covers at the end. */
@Composable
internal fun DetailsCredits(
    credits: List<BridgeDetailsCredit>,
    opens: DetailsOpens,
    showsTracks: Boolean,
) {
    val context = LocalContext.current
    credits.forEach { credit ->
        DetailsRow(
            name = linkedNames(credit.people, opens.person),
            role = AnnotatedString(context.creditRoleText(credit.role)),
            tracks = if (showsTracks) context.trackRunsText(credit.tracks) else null,
        )
    }
}

/** [names] as the person's language lists them, each name that has a page opening it with [open]. */
@Composable
internal fun linkedNames(
    names: List<BridgeNameLink>,
    open: (BridgePersonLink) -> Unit,
): AnnotatedString {
    val locale = LocalContext.current.currentLocale()
    return remember(names, locale, open) {
        val text = ListFormatter.getInstance(locale).format(names.map { it.name })
        buildAnnotatedString {
            append(text)
            var from = 0
            for (person in names) {
                val start = text.indexOf(person.name, from)
                check(start >= 0) { "${person.name} is not in $text, which lists it" }
                from = start + person.name.length
                person.link?.let { link ->
                    addLink(
                        LinkAnnotation.Clickable(tag = person.name, linkInteractionListener = { open(link) }),
                        start,
                        from,
                    )
                }
            }
        }
    }
}
