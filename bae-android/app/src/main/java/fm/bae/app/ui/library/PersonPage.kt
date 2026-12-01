package fm.bae.app.ui.library

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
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
import androidx.compose.ui.text.LinkAnnotation
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.text.withLink
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.data.PageError
import fm.bae.app.data.PersonRow
import fm.bae.app.namesLine
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.NoticeLook
import fm.bae.app.ui.components.retryAction
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgePersonBio
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgePersonText
import uniffi.bae_bridge.BridgeWebLink

/** How many rows a section lists on the page before See all opens the rest. */
internal const val PERSON_SECTION_ROWS = 5

/** The side of the round picture that heads the page. */
private val PERSON_HEAD_PICTURE = 96.dp

/** One section of a person's page: its heading, its count, and the rows it lists on the page. */
internal class PersonSectionShown(
    val kind: BridgePersonSectionKind,
    val title: String,
    val count: Int,
    /** Why the section's rows could not be read, while a read of them stands failed. */
    val failure: PageError?,
    /** The row at a place, or null while the section's read has not delivered it. */
    val rowAt: (Int) -> PersonRow?,
) {
    /** How many rows the page lists: all of them up to [PERSON_SECTION_ROWS]. */
    val listed: Int get() = minOf(count, PERSON_SECTION_ROWS)

    /** Whether the section has rows the page does not list. */
    val hasMore: Boolean get() = count > PERSON_SECTION_ROWS
}

/**
 * A person's page below its bar: the header, the bio, each section under its pinned heading, then the links as
 * rows. [state] is the list's scroll, which the bar reads to show the person's small picture and name.
 */
@Composable
internal fun PersonPageContent(
    head: BridgePersonHead,
    text: BridgePersonText?,
    sections: List<PersonSectionShown>,
    state: LazyListState,
    onSelectAlbum: (String) -> Unit,
    onSelectWork: (String) -> Unit,
    onSeeAll: (PersonSectionShown) -> Unit,
    onOpenLink: (BridgeWebLink) -> Unit,
    modifier: Modifier = Modifier,
) {
    LazyColumn(state = state, modifier = modifier.fillMaxSize()) {
        item(key = "head") { PersonHeader(head) }
        text?.bio?.let { bio -> item(key = "bio") { PersonBio(bio) } }
        for (section in sections) {
            stickyHeader(key = "heading-${section.title}") {
                Box(modifier = Modifier.background(MaterialTheme.colorScheme.background)) {
                    AndroidSearchSection(
                        title = section.title,
                        count = section.count,
                        onSeeAll = if (section.hasMore) ({ onSeeAll(section) }) else null,
                    )
                }
            }
            section.failure?.let { failure ->
                item(key = "failure-${section.title}") {
                    AndroidNotice(
                        error = failure.error,
                        modifier = Modifier.padding(horizontal = ThemeSpace.edge),
                        action = failure.error.retryAction(onClick = failure.onRetry),
                        look = NoticeLook.QUIET,
                    )
                }
            }
            items(
                count = section.listed,
                key = { index -> section.rowAt(index)?.key ?: "${section.title}-slot-$index" },
            ) { index ->
                section.rowAt(index)?.let { PersonRowContent(it, onSelectAlbum, onSelectWork) }
            }
        }
        val links = text?.links.orEmpty()
        if (links.isNotEmpty()) {
            item(key = "links-heading") { AndroidSearchSection(stringResource(R.string.person_links)) }
            items(links, key = { it.url }) { link -> PersonLinkRow(link, onClick = { onOpenLink(link) }) }
        }
    }
}

/** The header: the round picture, and beside it the name and, under the name, the other names the credits print. */
@Composable
private fun PersonHeader(head: BridgePersonHead) {
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        PersonPicture(picture = head.picture, size = PERSON_HEAD_PICTURE)
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline)) {
            Text(text = head.name, style = ThemeText.androidTitle.style)
            if (head.otherNames.isNotEmpty()) {
                Text(
                    text =
                        stringResource(
                            R.string.person_also_credited_as,
                            LocalContext.current.namesLine(head.otherNames.map { it.credit.name }),
                        ),
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

/** A person's round picture, or an empty round tile for a person with none. */
@Composable
internal fun PersonPicture(
    picture: BridgeImageRef?,
    size: Dp,
    modifier: Modifier = Modifier,
) {
    if (picture == null) {
        Box(modifier.size(size).clip(CircleShape).background(BaeTheme.surfaces.missingArt))
    } else {
        Artwork(cover = picture, cornerRadius = size / 2, iconPadding = size / 4, modifier = modifier.size(size))
    }
}

/** The bio in secondary text, cut to a few lines with More until the person opens it, then its source. */
@Composable
private fun PersonBio(bio: BridgePersonBio) {
    var open by remember(bio.text) { mutableStateOf(false) }
    var cut by remember(bio.text) { mutableStateOf(false) }
    Column(
        modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related),
        verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline),
    ) {
        Text(
            text = bio.text,
            style = ThemeText.body.style,
            color = MaterialTheme.colorScheme.onSurfaceVariant,
            maxLines = if (open) Int.MAX_VALUE else BIO_LINES,
            overflow = TextOverflow.Ellipsis,
            onTextLayout = { if (!open) cut = it.hasVisualOverflow },
        )
        if (cut && !open) {
            Text(
                text = stringResource(R.string.person_bio_more),
                style = ThemeText.body.style,
                color = MaterialTheme.colorScheme.primary,
                modifier = Modifier.clickable(role = Role.Button) { open = true },
            )
        }
        Text(
            text = stringResource(R.string.person_bio_source, bio.source.siteName()),
            style = ThemeText.detail.style,
            color = BaeTheme.colors.textTertiary,
        )
    }
}

/** How many lines of the bio show before More. */
private const val BIO_LINES = 4

private fun BridgePersonSource.siteName(): String =
    when (this) {
        BridgePersonSource.WIKIPEDIA -> "Wikipedia"
        BridgePersonSource.DISCOGS -> "Discogs"
        BridgePersonSource.MUSIC_BRAINZ -> "MusicBrainz"
    }

/** One row of a section: an album, or a work. */
@Composable
internal fun PersonRowContent(
    row: PersonRow,
    onSelectAlbum: (String) -> Unit,
    onSelectWork: (String) -> Unit,
) {
    val context = LocalContext.current
    when (row) {
        is PersonRow.Album -> {
            val album = row.appearance.album
            AndroidLibraryRow(
                title = album.title,
                subtitle =
                    context.namesLine(
                        listOf(
                            row.appearance.displayArtistLine?.let(context::creditLineText),
                            album.year?.let(context::yearText),
                        ),
                    ),
                art = album.cover,
                inset = true,
                onClick = { onSelectAlbum(album.id) },
            )
        }

        is PersonRow.Work -> {
            AndroidLibraryRow(
                title = row.work.title,
                subtitle = row.work.composerNames,
                art = row.work.representativeCover,
                part = row.part,
                inset = true,
                onClick = { onSelectWork(row.work.workId) },
            )
        }
    }
}

/** A link: its site's mark and the site's name, with no web address. */
@Composable
private fun PersonLinkRow(
    link: BridgeWebLink,
    onClick: () -> Unit,
) {
    val name = link.site.name()
    val label =
        buildAnnotatedString {
            withLink(LinkAnnotation.Clickable(tag = link.url, linkInteractionListener = { onClick() })) { append(name) }
        }
    Row(
        modifier = Modifier.fillMaxWidth().padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        SiteMark(kind = link.site.markKind, size = 18.dp)
        Text(text = label, style = ThemeText.body.style)
    }
}

/** The name a link shows for its site: the site's own name, or the host of any other site. */
internal fun BridgeLinkSite.name(): String =
    when (this) {
        BridgeLinkSite.Wikipedia -> "Wikipedia"
        BridgeLinkSite.Wikidata -> "Wikidata"
        BridgeLinkSite.Discogs -> "Discogs"
        BridgeLinkSite.MusicBrainz -> "MusicBrainz"
        is BridgeLinkSite.Other -> host
    }
