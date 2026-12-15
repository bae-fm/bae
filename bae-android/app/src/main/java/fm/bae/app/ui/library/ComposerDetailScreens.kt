package fm.bae.app.ui.library

import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.items
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import fm.bae.app.R
import fm.bae.app.data.LibraryQueryStores
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.data.collectShownFor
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
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeWorkSummary

/** What a work's page shows: the work, its parts, the releases that perform it, its recordings and their [sections]. */
data class WorkPage(
    val work: BridgeWorkSummary,
    val parts: List<BridgeWorkSummary>,
    val releases: List<BridgeWorkReleaseSummary>,
    val tracks: List<BridgeListedTrack>,
    val sections: BridgeWorkSections,
)

/**
 * What the page's five reads answer together: the first failure, else nothing until every read answers, else no page
 * when the head says the library holds no such work. Every other read answers a work the library holds with a value, so
 * one that answers none is a bug.
 */
fun workPageState(
    head: LiveQueryState<BridgeWorkSummary?>,
    parts: LiveQueryState<List<BridgeWorkSummary>?>,
    releases: LiveQueryState<List<BridgeWorkReleaseSummary>?>,
    tracks: LiveQueryState<List<BridgeListedTrack>?>,
    sections: LiveQueryState<BridgeWorkSections?>,
): LiveQueryState<WorkPage?> {
    val reads = listOf(head, parts, releases, tracks, sections)
    val failure = reads.firstNotNullOfOrNull { it as? LiveQueryState.Failed }
    return when {
        failure != null -> {
            failure
        }

        reads.any { it !is LiveQueryState.Answered } -> {
            LiveQueryState.Waiting
        }

        else -> {
            val work = (head as LiveQueryState.Answered).value
            LiveQueryState.Answered(
                work?.let {
                    WorkPage(
                        it,
                        answered("parts", parts),
                        answered("releases", releases),
                        answered("tracks", tracks),
                        answered("sections", sections),
                    )
                },
            )
        }
    }
}

/** The value of the work page's read [name] for a work the library holds, which every such read answers with one. */
private fun <Value : Any> answered(
    name: String,
    read: LiveQueryState<Value?>,
): Value = checkNotNull((read as LiveQueryState.Answered).value) { "the work page's $name read answered no value" }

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
    val query = rememberWorkPage(session.libraryQueries, workId)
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
            remember(query) {
                derivedStateOf {
                    query.value.answer?.let { BarSubject(it.work.title, BarPicture.Cover(it.work.representativeCover)) }
                }
            },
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

/**
 * The page of the work [workId] as its five reads answer. It changes only when the page does, so an answer that
 * leaves the page waiting runs nothing.
 */
@Composable
private fun rememberWorkPage(
    queries: LibraryQueryStores,
    workId: String,
): State<LiveQueryState<WorkPage?>> {
    val head = queries.workHead.collectShownFor(workId)
    val parts = queries.workParts.collectShownFor(workId)
    val releases = queries.workReleases.collectShownFor(workId)
    val tracks = queries.workTracks.collectShownFor(workId)
    val sections = queries.workSections.collectShownFor(workId)
    return remember(head, parts, releases, tracks, sections) {
        derivedStateOf { workPageState(head.value, parts.value, releases.value, tracks.value, sections.value) }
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
        if (detail.sections.childWorkCount > 0uL) {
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
        if (detail.sections.releaseCount > 0uL) {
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
        if (detail.sections.trackCount > 0uL) {
            item { AndroidSearchSection(stringResource(R.string.search_section_recordings)) }
            items(detail.tracks, key = { it.trackId }) { recording ->
                // Derived, so that a play or a pause runs only the row whose mark changes.
                val current by
                    remember(currentTrackId, recording.trackId) {
                        derivedStateOf { currentTrackId() == recording.trackId }
                    }
                AndroidTrackRow(
                    data = context.listedTrackRow(recording, current = current),
                    menu = track.menu(recording, onPlay = { track.playRelease(recording) }),
                    onClick = { track.openAlbum(recording) },
                )
            }
        }
    }
}
