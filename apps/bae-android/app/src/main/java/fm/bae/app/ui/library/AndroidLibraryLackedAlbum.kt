package fm.bae.app.ui.library

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.Dp
import fm.bae.app.R
import fm.bae.app.creditLineText
import fm.bae.app.durationClockLabel
import fm.bae.app.session.OpenLibrary
import fm.bae.app.text
import fm.bae.app.ui.albumpage.AndroidAlbumPageContent
import fm.bae.app.ui.albumpage.AndroidLackedAlbumHeader
import fm.bae.app.ui.albumpage.ReleaseDetailsContent
import fm.bae.app.ui.albumpage.block
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidEyebrow
import fm.bae.app.ui.components.AndroidNote
import fm.bae.app.ui.components.AndroidSpinner
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.TrackLead
import fm.bae.app.ui.components.TrackRowData
import fm.bae.app.ui.components.rememberPositionColumnWidth
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeKeptLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbumContent
import uniffi.bae_bridge_albums.BridgeLackedTrack
import uniffi.bae_bridge_albums.BridgeLackedTrackGroup

/**
 * The page of an album the library lacks, named by the id its catalogs' lists give it: its cover, title, artists and
 * year, then the tracks, credits and catalog links of the release bae reads it from.
 */
@Composable
fun AndroidLibraryLackedAlbum(
    session: OpenLibrary,
    itemId: String,
    onBack: () -> Unit,
    backLabel: String,
    detailsOpens: DetailsOpens,
    onSelectAlbum: (String) -> Unit,
    modifier: Modifier = Modifier,
) {
    AndroidLackedPageScreen(
        session = session,
        store = session.libraryQueries.lackedAlbum,
        id = itemId,
        onBack = onBack,
        backLabel = backLabel,
        loadFailed = R.string.album_detail_load_failed,
        unlisted = R.string.lacked_album_unlisted,
        subject = { BarSubject(it.title, BarPicture.CatalogCover(it.coverUrl)) },
        modifier = modifier.countsLayout("AndroidLibraryLackedAlbum"),
    ) { page, listState ->
        LackedAlbumContent(page, listState, detailsOpens, onSelectAlbum)
    }
}

/**
 * The page's head, then what bae has of the release, then its links and Discogs' data notice, as the album page's
 * details list them.
 */
@Composable
fun LackedAlbumContent(
    page: BridgeLackedAlbum,
    listState: LazyListState,
    opens: DetailsOpens,
    onSelectAlbum: (String) -> Unit,
) {
    val context = LocalContext.current
    val kept = (page.content as? BridgeLackedAlbumContent.Kept)?.album
    val positionColumnWidth = rememberPositionColumnWidth(kept?.positionLabels().orEmpty())
    AndroidAlbumPageContent(listState, modifier = Modifier.countsLayout("LackedAlbumContent")) {
        block {
            AndroidLackedAlbumHeader(
                title = page.title,
                artist = page.artist(context),
                year = page.year,
                coverUrl = page.coverUrl,
                onViewInLibrary = page.heldAlbumId?.let { albumId -> { onSelectAlbum(albumId) } },
            )
        }
        when (val content = page.content) {
            is BridgeLackedAlbumContent.Fetching -> {
                item { LackedFetching(R.string.lacked_album_fetching) }
            }

            is BridgeLackedAlbumContent.Unread -> {
                block {
                    AndroidNote(
                        text = context.lackedAlbumFailureLine(content.failure, content.catalog),
                        modifier = Modifier.padding(top = ThemeSpace.related),
                    )
                }
            }

            is BridgeLackedAlbumContent.Kept -> {
                lackedTracks(content.album.trackGroups, positionColumnWidth, context)
            }
        }
        item {
            ReleaseDetailsContent(
                lines = emptyList(),
                sections = kept?.sections.orEmpty(),
                catalogs = page.catalogs,
                discogsPage = kept?.discogsPage,
                positionColumnWidth = positionColumnWidth,
                opens = opens,
            )
        }
    }
}

/** The wait for what bae reads of an album or a work the library lacks, saying what it fetches. */
@Composable
internal fun LackedFetching(
    @StringRes words: Int,
) {
    Box(
        modifier =
            Modifier
                .fillMaxWidth()
                .padding(horizontal = ThemeSpace.edge, vertical = ThemeSpace.section)
                .countsLayout("LackedFetching"),
        contentAlignment = Alignment.Center,
    ) {
        AndroidSpinner(stringResource(words))
    }
}

/** The artists under the title: the kept release's, else the line the catalogs' lists print. */
private fun BridgeLackedAlbum.artist(context: Context): String =
    when (val content = content) {
        is BridgeLackedAlbumContent.Kept -> context.creditLineText(content.album.artistLine)
        is BridgeLackedAlbumContent.Fetching -> content.credit.orEmpty()
        is BridgeLackedAlbumContent.Unread -> content.credit.orEmpty()
    }

private fun BridgeKeptLackedAlbum.positionLabels(): List<String> =
    trackGroups.flatMap { group -> group.tracks.map { it.position } }

/** The album's tracks as the album page lists its own, a group for each disc, on rows that nothing plays. */
private fun LazyListScope.lackedTracks(
    groups: List<BridgeLackedTrackGroup>,
    positionColumnWidth: Dp,
    context: Context,
) {
    groups.forEach { group ->
        group.heading?.let { heading ->
            item {
                Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge)) {
                    AndroidEyebrow(text = heading.text(context))
                }
            }
        }
        items(group.tracks) { track ->
            Box(modifier = Modifier.padding(horizontal = ThemeSpace.edge)) {
                AndroidTrackRow(data = context.lackedTrackRow(track, positionColumnWidth), menu = null)
            }
        }
    }
}

private fun Context.lackedTrackRow(
    track: BridgeLackedTrack,
    positionColumnWidth: Dp,
) = TrackRowData(
    title = track.title,
    line = track.artistLine?.let { creditLineText(it) },
    duration = track.duration?.let { durationClockLabel(it) },
    lead = TrackLead.Position(track.position, positionColumnWidth),
)
