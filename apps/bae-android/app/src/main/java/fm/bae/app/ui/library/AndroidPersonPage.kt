package fm.bae.app.ui.library

import android.net.Uri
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
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.State
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.isTraversalGroup
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.traversalIndex
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import fm.bae.app.DisplayError
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.data.PageError
import fm.bae.app.data.PersonRow
import fm.bae.app.namesLine
import fm.bae.app.ui.BaeTheme
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.appearance.ThemeText
import fm.bae.app.ui.components.AndroidDiscogsDataNotice
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidLibraryRowPlaceholder
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.PageErrorNotice
import fm.bae.app.ui.components.PersonPicture
import fm.bae.app.ui.components.SiteLinkRow
import fm.bae.app.ui.components.name
import fm.bae.app.ui.work.countsLayout
import fm.bae.app.yearText
import uniffi.bae_bridge_people.BridgePersonBio
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonSection
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonSource
import uniffi.bae_bridge_people.BridgeWebLink
import uniffi.bae_bridge_shared.bridgeDiscogsDataNotice

/** What a tap on a row of a person's page opens: an album, a work or another person's page. */
class PersonOpens(
    val onAlbum: (String) -> Unit,
    val onWork: (String) -> Unit,
    val onPerson: (String) -> Unit,
)

/** The side of the round picture that heads the page. */
private val PERSON_HEAD_PICTURE = 96.dp

/** One section of a person's page: what core says it has, its heading's words, and the rows it lists on the page. */
class PersonSectionShown(
    val section: BridgePersonSection,
    val title: String,
    /** Why the section's rows could not be read, while a read of them stands failed. */
    val failure: PageError?,
    /** The row at a place, or null while the section's read has not delivered it. */
    val rowAt: (Int) -> PersonRow?,
    /** How many places the page lays out of the section. */
    val positions: () -> Int,
    /** The page the notice about data from Discogs under the section's rows opens, while it shows any. */
    val discogsPage: () -> Uri?,
) {
    val kind: BridgePersonSectionKind get() = section.kind
}

/**
 * A person's page below its bar: the header, the bio, each section under its pinned heading, then the links as
 * rows. [state] is the list's scroll, which the bar reads to show the person's small picture and name. The page
 * takes its bio, the Discogs page its data notice opens and its links as states that only their own composables and
 * this page read, so that the text's answer runs those and not the screen above. [discogsDataNotice] gives the words
 * of the notice.
 */
@Composable
fun AndroidPersonPage(
    head: BridgePersonHead,
    bio: State<BridgePersonBio?>,
    discogsPage: State<Uri?>,
    links: State<List<BridgeWebLink>?>,
    sections: List<PersonSectionShown>,
    state: LazyListState,
    opens: PersonOpens,
    onSeeAll: (PersonSectionShown) -> Unit,
    onOpenLink: (BridgeWebLink) -> Unit,
    modifier: Modifier = Modifier,
    linkFailure: (url: String) -> DisplayError? = { null },
    discogsDataNotice: () -> String = ::bridgeDiscogsDataNotice,
) {
    // Read here, in the page's own body, so that the links' answer runs the page and not the screen above it.
    val shownLinks = links.value
    LazyColumn(state = state, modifier = modifier.fillMaxSize().countsLayout("AndroidPersonPage")) {
        // The page's header, which the bar's title follows as it scrolls away: the head, the bio and the notice about
        // data from Discogs.
        item(key = "head") {
            Column(modifier = Modifier.countsLayout("PersonPageHeader")) {
                PersonHeader(head)
                ShownBio(bio)
                ShownDiscogsNotice(discogsPage, discogsDataNotice)
            }
        }
        for (section in sections) {
            stickyHeader(key = "heading-${section.title}") { index ->
                // A heading at or above the first visible item is the pinned one.
                val pinned by remember(state, index) { derivedStateOf { state.firstVisibleItemIndex >= index } }
                Box(
                    modifier =
                        Modifier
                            .background(MaterialTheme.colorScheme.background)
                            // TalkBack sorts by place on screen, and the pinned heading covers a row that starts
                            // above it, so the pinned heading takes an earlier place than the rows.
                            .semantics {
                                isTraversalGroup = true
                                if (pinned) traversalIndex = -1f
                            },
                ) {
                    AndroidSearchSection(
                        title = section.title,
                        count = { section.section.count.toInt() },
                        onSeeAll = if (section.section.showsSeeAll) ({ onSeeAll(section) }) else null,
                    )
                }
            }
            section.failure?.let { failure ->
                item(key = "failure-${section.title}") { PageErrorNotice(failure) }
            }
            items(
                count = section.positions(),
                key = { index -> "${section.title}-${section.rowAt(index)?.key ?: "slot-$index"}" },
            ) { index ->
                val row = section.rowAt(index)
                if (row == null) AndroidLibraryRowPlaceholder(inset = true) else PersonRowContent(row, opens)
            }
            section.discogsPage()?.let { page ->
                item(key = "discogs-${section.title}") {
                    AndroidDiscogsDataNotice(words = discogsDataNotice(), page = page)
                }
            }
        }
        shownLinks?.let { links ->
            item(key = "links-heading") { AndroidSearchSection(stringResource(R.string.person_links)) }
            items(links, key = { it.url }) { link ->
                PersonLinkRow(link, failure = linkFailure(link.url), onClick = { onOpenLink(link) })
            }
        }
    }
}

/** The bio, once the text has one. */
@Composable
private fun ShownBio(bio: State<BridgePersonBio?>) {
    bio.value?.let { PersonBio(it) }
}

/** The notice about data from Discogs at the head's end, once the text names the page with the data. */
@Composable
private fun ShownDiscogsNotice(
    page: State<Uri?>,
    words: () -> String,
) {
    page.value?.let {
        Column(modifier = Modifier.padding(bottom = ThemeSpace.related).countsLayout("ShownDiscogsNotice")) {
            AndroidDiscogsDataNotice(words = words(), page = it)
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
                .padding(start = ThemeSpace.edge, end = ThemeSpace.edge, top = ThemeSpace.related)
                .countsLayout("PersonHeader"),
        horizontalArrangement = Arrangement.spacedBy(ThemeSpace.edge),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        PersonPicture(picture = head.picture, size = PERSON_HEAD_PICTURE)
        Column(verticalArrangement = Arrangement.spacedBy(ThemeSpace.line)) {
            Text(
                text = head.name,
                style = ThemeText.title.style,
                modifier = Modifier.padding(bottom = ThemeSpace.inline),
            )
            head.alsoKnownAs?.let { names ->
                Text(
                    text =
                        stringResource(
                            R.string.person_also_known_as,
                            LocalContext.current.namesLine(names.map { it.name }),
                        ),
                    style = ThemeText.detail.style,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            }
        }
    }
}

/**
 * The bio in secondary text, cut to a few lines with More until the person opens it, then its source. Discogs' data
 * notice under the bio names a Discogs source, so that bio has no line of its own.
 */
@Composable
private fun PersonBio(bio: BridgePersonBio) {
    var open by remember(bio.text) { mutableStateOf(false) }
    var cut by remember(bio.text) { mutableStateOf(false) }
    val credited = bio.source != BridgePersonSource.DISCOGS
    Column(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge)
                .padding(top = ThemeSpace.edge, bottom = if (credited) ThemeSpace.related else 0.dp)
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
        if (credited) {
            Text(
                text = stringResource(R.string.person_bio_source, bio.source.siteName()),
                style = ThemeText.detail.style,
                color = BaeTheme.colors.textTertiary,
            )
        }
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
                onClick = { opens.onWork(row.work.pageWorkId) },
                modifier = Modifier.countsLayout("PersonRowContent"),
            )
        }
    }
}

/** A link: its site's mark and the site's name, with no web address. */
@Composable
private fun PersonLinkRow(
    link: BridgeWebLink,
    failure: DisplayError?,
    onClick: () -> Unit,
) {
    SiteLinkRow(
        site = link.site,
        name = link.site.name(),
        onClick = onClick,
        failure = failure,
        modifier = Modifier.countsLayout("PersonLinkRow"),
    )
}
