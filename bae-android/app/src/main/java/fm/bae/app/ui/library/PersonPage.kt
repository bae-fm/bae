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
import fm.bae.app.ui.components.Artwork
import fm.bae.app.ui.components.PageErrorNotice
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeLinkSite
import uniffi.bae_bridge.BridgePersonBio
import uniffi.bae_bridge.BridgePersonHead
import uniffi.bae_bridge.BridgePersonSection
import uniffi.bae_bridge.BridgePersonSectionKind
import uniffi.bae_bridge.BridgePersonShownText
import uniffi.bae_bridge.BridgePersonSource
import uniffi.bae_bridge.BridgeWebLink

/** What a tap on a row of a person's page opens: an album, a work or another person's page. */
internal class PersonOpens(
    val onAlbum: (String) -> Unit,
    val onWork: (String) -> Unit,
    val onPerson: (String) -> Unit,
)

/** The side of the round picture that heads the page. */
private val PERSON_HEAD_PICTURE = 96.dp

/** One section of a person's page: what core says it has, its heading's words, and the rows it lists on the page. */
internal class PersonSectionShown(
    val section: BridgePersonSection,
    val title: String,
    /** Why the section's rows could not be read, while a read of them stands failed. */
    val failure: PageError?,
    /** The row at a place, or null while the section's read has not delivered it. */
    val rowAt: (Int) -> PersonRow?,
) {
    val kind: BridgePersonSectionKind get() = section.kind
}

/**
 * A person's page below its bar: the header, the bio, each section under its pinned heading, then the links as
 * rows. [state] is the list's scroll, which the bar reads to show the person's small picture and name.
 */
@Composable
internal fun PersonPageContent(
    head: BridgePersonHead,
    text: BridgePersonShownText?,
    sections: List<PersonSectionShown>,
    state: LazyListState,
    opens: PersonOpens,
    onSeeAll: (PersonSectionShown) -> Unit,
    onOpenLink: (BridgeWebLink) -> Unit,
    modifier: Modifier = Modifier,
) {
    LazyColumn(state = state, modifier = modifier.fillMaxSize().countsLayout("PersonPageContent")) {
        // The page's header, which the bar's title follows as it scrolls away: the head and the bio.
        item(key = "head") {
            Column(modifier = Modifier.countsLayout("PersonPageHeader")) {
                PersonHeader(head)
                text?.bio?.let { bio -> PersonBio(bio) }
            }
        }
        for (section in sections) {
            stickyHeader(key = "heading-${section.title}") {
                Box(modifier = Modifier.background(MaterialTheme.colorScheme.background)) {
                    AndroidSearchSection(
                        title = section.title,
                        count = section.section.count.toInt(),
                        onSeeAll = if (section.section.showsSeeAll) ({ onSeeAll(section) }) else null,
                    )
                }
            }
            section.failure?.let { failure ->
                item(key = "failure-${section.title}") { PageErrorNotice(failure) }
            }
            items(
                count = section.section.shown.toInt(),
                key = { index -> "${section.title}-${section.rowAt(index)?.key ?: "slot-$index"}" },
            ) { index ->
                section.rowAt(index)?.let { PersonRowContent(it, opens) }
            }
        }
        text?.links?.let { links ->
            item(key = "links-heading") { AndroidSearchSection(stringResource(R.string.person_links)) }
            items(links, key = { it.url }) { link -> PersonLinkRow(link, onClick = { onOpenLink(link) }) }
        }
    }
}

/** The header: the round picture, and beside it the name and, under the name, the other names the credits print. */
@Composable
private fun PersonHeader(head: BridgePersonHead) {
    Row(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group)
                .countsLayout("PersonHeader"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        PersonPicture(picture = head.picture, size = PERSON_HEAD_PICTURE)
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.inline)) {
            Text(text = head.name, style = ThemeText.title.style)
            head.alsoCreditedAs?.let { names ->
                Text(
                    text =
                        stringResource(
                            R.string.person_also_credited_as,
                            LocalContext.current.namesLine(names.map { it.name }),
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
        Box(
            modifier
                .size(size)
                .clip(CircleShape)
                .background(BaeTheme.surfaces.missingArt)
                .countsLayout("PersonPicture"),
        )
    } else {
        Artwork(
            cover = picture,
            cornerRadius = size / 2,
            iconPadding = size / 4,
            modifier = modifier.size(size).countsLayout("PersonPicture"),
        )
    }
}

/** The bio in secondary text, cut to a few lines with More until the person opens it, then its source. */
@Composable
private fun PersonBio(bio: BridgePersonBio) {
    var open by remember(bio.text) { mutableStateOf(false) }
    var cut by remember(bio.text) { mutableStateOf(false) }
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.related)
                .countsLayout("PersonBio"),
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

@Composable
internal fun BridgePersonSource.siteName(): String =
    stringResource(
        when (this) {
            BridgePersonSource.WIKIPEDIA -> R.string.site_wikipedia
            BridgePersonSource.DISCOGS -> R.string.site_discogs
            BridgePersonSource.MUSIC_BRAINZ -> R.string.site_musicbrainz
        },
    )

/** One row of a section: an album, or a work. */
@Composable
internal fun PersonRowContent(
    row: PersonRow,
    opens: PersonOpens,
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
                onClick = { opens.onAlbum(album.id) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.Member -> {
            AndroidLibraryRow(
                title = row.member.name,
                subtitle = context.namesLine(row.member.instruments),
                art = row.member.picture,
                missing = row.member.picture == null,
                inset = true,
                onClick = { opens.onPerson(row.member.personId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }

        is PersonRow.Work -> {
            AndroidLibraryRow(
                title = row.work.work.title,
                subtitle = row.work.work.composerNames,
                art = row.work.work.representativeCover,
                part = row.work.part,
                inset = true,
                onClick = { opens.onWork(row.work.work.workId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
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
    SiteLinkRow(
        site = link.site,
        name = link.site.name(),
        tag = link.url,
        onClick = onClick,
        modifier = Modifier.countsLayout("PersonLinkRow"),
    )
}

/** A row that opens a site: the [site]'s mark and its [name] in the accent, with the link named by [tag]. */
@Composable
internal fun SiteLinkRow(
    site: BridgeLinkSite,
    name: String,
    tag: String,
    modifier: Modifier = Modifier,
    onClick: () -> Unit,
) {
    val label =
        buildAnnotatedString {
            withLink(LinkAnnotation.Clickable(tag = tag, linkInteractionListener = { onClick() })) { append(name) }
        }
    Row(
        modifier =
            modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.group)
                .countsLayout("SiteLinkRow"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.group),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        SiteMark(site = site, size = 18.dp)
        Text(text = label, style = ThemeText.body.style, color = MaterialTheme.colorScheme.primary)
    }
}

/** The name a link shows for its site, with no web address. */
@Composable
internal fun BridgeLinkSite.name(): String =
    stringResource(
        when (this) {
            BridgeLinkSite.WIKIPEDIA -> R.string.site_wikipedia
            BridgeLinkSite.WIKIDATA -> R.string.site_wikidata
            BridgeLinkSite.DISCOGS -> R.string.site_discogs
            BridgeLinkSite.MUSIC_BRAINZ -> R.string.site_musicbrainz
            BridgeLinkSite.ALL_MUSIC -> R.string.site_allmusic
            BridgeLinkSite.BANDCAMP -> R.string.site_bandcamp
            BridgeLinkSite.YOU_TUBE -> R.string.site_youtube
            BridgeLinkSite.INSTAGRAM -> R.string.site_instagram
            BridgeLinkSite.SOUND_CLOUD -> R.string.site_soundcloud
            BridgeLinkSite.FACEBOOK -> R.string.site_facebook
            BridgeLinkSite.WEBSITE -> R.string.site_website
        },
    )
