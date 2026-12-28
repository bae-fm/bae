package fm.bae.app.ui.library

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.creditRoleText
import fm.bae.app.factsLine
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.albumpage.CatalogLinks
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidButton
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.ButtonAlign
import fm.bae.app.ui.components.ButtonKind
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeLackedWorkContent
import uniffi.bae_bridge_people.BridgeLackedWorkPart
import uniffi.bae_bridge_people.BridgeLackedWorkWriter
import uniffi.bae_bridge_shared.BridgeCatalog
import uniffi.bae_bridge_shared.BridgeReleaseRecord
import uniffi.bae_bridge_shared.BridgeWorkPage
import uniffi.bae_bridge_shared.bridgeCatalogName

/**
 * The page of a work the library lacks, named by its MusicBrainz id: its title, then its type, the people who wrote
 * it, the works that are its parts and its link to MusicBrainz.
 */
@Composable
fun AndroidLibraryLackedWork(
    session: OpenLibrary,
    workKey: String,
    onBack: () -> Unit,
    backLabel: String,
    opens: DetailsOpens,
    modifier: Modifier = Modifier,
) {
    AndroidLackedPageScreen(
        session = session,
        store = session.libraryQueries.lackedWork,
        id = workKey,
        onBack = onBack,
        backLabel = backLabel,
        loadFailed = R.string.work_detail_load_failed,
        unlisted = R.string.lacked_work_unlisted,
        subject = { BarSubject(it.title, BarPicture.Cover(null)) },
        modifier = modifier.countsLayout("AndroidLibraryLackedWork"),
    ) { page, listState ->
        LackedWorkContent(page, listState, opens)
    }
}

/** The work's row, then what bae has of the work, then its link to MusicBrainz. */
@Composable
fun LackedWorkContent(
    page: BridgeLackedWork,
    listState: LazyListState,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    LazyColumn(state = listState, modifier = Modifier.fillMaxSize().countsLayout("LackedWorkContent")) {
        item { LackedWorkHead(page, opens) }
        when (val content = page.content) {
            is BridgeLackedWorkContent.Fetching -> {
                item { LackedFetching(R.string.lacked_work_fetching) }
            }

            is BridgeLackedWorkContent.Unread -> {
                item {
                    val catalog = bridgeCatalogName(BridgeCatalog.MUSIC_BRAINZ)
                    AndroidNote(
                        text = context.lackedWorkFailureLine(content.failure, catalog),
                        modifier =
                            Modifier.padding(
                                start = ThemeSpace.edge,
                                top = ThemeSpace.related,
                                end = ThemeSpace.edge,
                            ),
                    )
                }
            }

            is BridgeLackedWorkContent.Kept -> {
                writers(content.work.writers, opens)
                parts(content.work.parts, opens)
            }
        }
        item {
            val records = listOf(BridgeReleaseRecord(BridgeCatalog.MUSIC_BRAINZ, page.musicbrainzUrl))
            CatalogLinks(records, Modifier.padding(bottom = ThemeSpace.section))
        }
    }
}

/**
 * The work's row, which says its type and that the library lacks it. Once the library holds the work, View in library
 * under the row takes those words' place.
 */
@Composable
private fun LackedWorkHead(
    page: BridgeLackedWork,
    opens: DetailsOpens,
) {
    val context = LocalContext.current
    val type = (page.content as? BridgeLackedWorkContent.Kept)?.work?.workType
    val lacking = if (page.heldWorkId == null) stringResource(R.string.person_item_not_in_library) else null
    Column(modifier = Modifier.countsLayout("LackedWorkHead")) {
        AndroidLibraryRow(
            title = page.title,
            subtitle = context.factsLine(listOf(type, lacking)),
            missing = true,
            inset = true,
        )
        page.heldWorkId?.let { workId ->
            AndroidButton(
                onClick = { opens.work(BridgeWorkPage.Held(workId)) },
                kind = ButtonKind.TEXT,
                alignTo = ButtonAlign.TEXT,
                modifier = Modifier.padding(horizontal = ThemeSpace.edge),
            ) {
                Text(stringResource(R.string.view_in_library))
            }
        }
    }
}

private fun LazyListScope.writers(
    writers: List<BridgeLackedWorkWriter>,
    opens: DetailsOpens,
) {
    if (writers.isEmpty()) return
    item { AndroidSearchSection(stringResource(R.string.track_menu_credits)) }
    items(writers) { writer ->
        AndroidLibraryRow(
            title = writer.name,
            subtitle = LocalContext.current.creditRoleText(writer.role),
            art = writer.picture,
            missing = writer.picture == null,
            round = true,
            inset = true,
            onClick = { opens.person(writer.link) },
        )
    }
}

private fun LazyListScope.parts(
    parts: List<BridgeLackedWorkPart>,
    opens: DetailsOpens,
) {
    if (parts.isEmpty()) return
    item { AndroidSearchSection(stringResource(R.string.search_section_works)) }
    items(parts) { part ->
        AndroidLibraryRow(
            title = part.title,
            subtitle = part.writers,
            missing = true,
            inset = true,
            onClick = { opens.work(part.page) },
        )
    }
}
