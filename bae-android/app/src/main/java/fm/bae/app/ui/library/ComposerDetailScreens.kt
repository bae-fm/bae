package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.metadataText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.AndroidLibraryRow
import fm.bae.app.ui.components.AndroidSearchSection
import fm.bae.app.ui.components.AndroidTrackRow
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.listedTrackRow
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge.BridgeListedTrack
import uniffi.bae_bridge.BridgeWorkReleaseSummary
import uniffi.bae_bridge.BridgeWorkSummary

/** What a work's page shows: the work, its parts, the releases that perform it and its recordings. */
data class WorkPage(
    val work: BridgeWorkSummary,
    val parts: List<BridgeWorkSummary>,
    val releases: List<BridgeWorkReleaseSummary>,
    val tracks: List<BridgeListedTrack>,
)

/**
 * What the page's four reads answer together: the first failure, else nothing until every read answers, else no page
 * when the library holds no such work.
 */
fun workPageState(
    head: LiveQueryState<BridgeWorkSummary?>,
    parts: LiveQueryState<List<BridgeWorkSummary>?>,
    releases: LiveQueryState<List<BridgeWorkReleaseSummary>?>,
    tracks: LiveQueryState<List<BridgeListedTrack>?>,
): LiveQueryState<WorkPage?> {
    val failure = listOf(head, parts, releases, tracks).firstNotNullOfOrNull { it as? LiveQueryState.Failed }
    val answers = listOf(head, parts, releases, tracks).map { it as? LiveQueryState.Answered }
    return when {
        failure != null -> {
            failure
        }

        answers.any { it == null } -> {
            LiveQueryState.Waiting
        }

        else -> {
            LiveQueryState.Answered(
                workPageOf(
                    (head as LiveQueryState.Answered).value,
                    (parts as LiveQueryState.Answered).value,
                    (releases as LiveQueryState.Answered).value,
                    (tracks as LiveQueryState.Answered).value,
                ),
            )
        }
    }
}

/** The page of four answers, or null when one says there is no such work. */
private fun workPageOf(
    work: BridgeWorkSummary?,
    parts: List<BridgeWorkSummary>?,
    releases: List<BridgeWorkReleaseSummary>?,
    tracks: List<BridgeListedTrack>?,
): WorkPage? =
    if (work == null || parts == null) {
        null
    } else if (releases == null || tracks == null) {
        null
    } else {
        WorkPage(work, parts, releases, tracks)
    }

@Composable
fun WorkDetailScreen(
    session: OpenLibrary,
    workId: String,
    onBack: () -> Unit,
    backLabel: String,
    onSelectWork: (String) -> Unit,
    modifier: Modifier = Modifier,
    onSelectAlbum: (String, String) -> Unit,
) {
    val queries = session.libraryQueries
    val head by queries.workHead.state.collectAsState()
    val parts by queries.workParts.state.collectAsState()
    val releases by queries.workReleases.state.collectAsState()
    val tracks by queries.workTracks.state.collectAsState()
    val query = workPageState(head, parts, releases, tracks)
    val track = rememberTrackActions(session)
    val nowPlaying = session.playback.nowPlaying.collectAsState()
    DisposableEffect(workId, session) {
        session.libraryQueries.showWork(workId)
        onDispose {
            session.libraryQueries.hideWork(workId)
        }
    }
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        barSubject =
            rememberUpdatedState(
                query.answer?.let { BarSubject(it.work.title, BarPicture.Cover(it.work.representativeCover)) },
            ),
        modifier = modifier.countsLayout("WorkDetailScreen"),
    ) { listState ->
        DetailAnswer(
            query = query,
            loadFailed = R.string.work_detail_load_failed,
            notFound = R.string.work_detail_not_found,
            onRetry = session.libraryQueries::retryWork,
        ) { detail ->
            WorkDetailContent(
                detail = detail,
                listState = listState,
                track = track,
                currentTrackId = { nowPlaying.value?.trackId },
                onSelectWork = onSelectWork,
                onSelectAlbum = onSelectAlbum,
            )
        }
    }
}

@Composable
fun WorkDetailContent(
    detail: WorkPage,
    listState: LazyListState,
    track: TrackActions,
    currentTrackId: () -> String?,
    onSelectWork: (String) -> Unit,
    onSelectAlbum: (String, String) -> Unit,
) {
    val context = LocalContext.current
    LazyColumn(state = listState, modifier = Modifier.fillMaxSize().countsLayout("WorkDetailContent")) {
        item {
            AndroidLibraryRow(
                title = detail.work.title,
                subtitle = detail.work.composerNames,
                art = detail.work.representativeCover,
                inset = true,
            )
        }
        if (detail.parts.isNotEmpty()) {
            item { AndroidSearchSection(stringResource(R.string.search_section_works)) }
            items(detail.parts, key = { it.workId }) { work ->
                AndroidLibraryRow(
                    title = work.title,
                    subtitle = work.composerNames,
                    art = work.representativeCover,
                    inset = true,
                    onClick = { onSelectWork(work.workId) },
                )
            }
        }
        if (detail.releases.isNotEmpty()) {
            item { AndroidSearchSection(stringResource(R.string.search_section_releases)) }
            items(detail.releases, key = { it.releaseId }) { release ->
                AndroidLibraryRow(
                    title = release.albumTitle,
                    subtitle = release.metadataText(context),
                    art = release.cover,
                    inset = true,
                    onClick = { onSelectAlbum(release.albumId, release.releaseId) },
                )
            }
        }
        if (detail.tracks.isNotEmpty()) {
            item { AndroidSearchSection(stringResource(R.string.search_section_recordings)) }
            items(detail.tracks, key = { it.trackId }) { recording ->
                AndroidTrackRow(
                    data = context.listedTrackRow(recording, current = recording.trackId == currentTrackId()),
                    menu = track.menu(recording, onPlay = { track.playRelease(recording) }),
                    onClick = { track.openAlbum(recording) },
                )
            }
        }
    }
}
