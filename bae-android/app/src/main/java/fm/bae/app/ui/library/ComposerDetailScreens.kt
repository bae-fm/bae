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
import uniffi.bae_bridge.BridgeWorkDetail

@Composable
internal fun WorkDetailScreen(
    session: OpenLibrary,
    workId: String,
    onBack: () -> Unit,
    backLabel: String,
    onSelectWork: (String) -> Unit,
    modifier: Modifier = Modifier,
    onSelectAlbum: (String, String) -> Unit,
) {
    val query by session.libraryQueries.work.state
        .collectAsState()
    val track = rememberTrackActions(session)
    val nowPlaying = session.playback.nowPlaying.collectAsState()
    DisposableEffect(workId, session) {
        session.libraryQueries.work.activate(workId)
        onDispose {
            session.libraryQueries.work.deactivate(workId)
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
            onRetry = session.libraryQueries.work::retry,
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
internal fun WorkDetailContent(
    detail: BridgeWorkDetail,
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
        if (detail.childWorkCount > 0u) {
            item { AndroidSearchSection(stringResource(R.string.search_section_works)) }
            items(detail.childWorks, key = { it.workId }) { work ->
                AndroidLibraryRow(
                    title = work.title,
                    subtitle = work.composerNames,
                    art = work.representativeCover,
                    inset = true,
                    onClick = { onSelectWork(work.workId) },
                )
            }
        }
        if (detail.releaseCount > 0u) {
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
        if (detail.trackCount > 0u) {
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
