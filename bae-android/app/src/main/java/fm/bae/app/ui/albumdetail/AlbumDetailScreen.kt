package fm.bae.app.ui.albumdetail

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import fm.bae.app.OpenLibrary
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.displayError
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidNotice
import fm.bae.app.ui.components.PageDeletion
import fm.bae.app.ui.components.PageDeletionShown
import fm.bae.app.ui.components.rememberPageDeletion
import fm.bae.app.ui.components.rememberPositionColumnWidth
import fm.bae.app.ui.components.retryAction
import fm.bae.app.ui.library.AndroidDetailScreen
import fm.bae.app.ui.library.TrackActions
import fm.bae.app.ui.library.rememberTrackActions
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberScreenScope
import uniffi.bae_bridge.BridgeAlbum
import uniffi.bae_bridge.BridgeAlbumDetailRequest
import uniffi.bae_bridge.BridgeAlbumRating
import uniffi.bae_bridge.BridgeImageRef
import uniffi.bae_bridge.BridgeRatingTarget
import uniffi.bae_bridge.BridgeRelease
import uniffi.bae_bridge.BridgeReleaseDetails
import uniffi.bae_bridge.BridgeReleasePlayability
import uniffi.bae_bridge.BridgeStars

internal data class AlbumPlaybackState(
    val currentTrackId: String?,
    val isPlaying: Boolean,
)

internal data class AlbumDetailCallbacks(
    val onSelectRelease: (String) -> Unit,
    /** Pauses the playing track the page shows. */
    val onPause: () -> Unit,
    /** Plays the paused track the page shows on. */
    val onResume: () -> Unit,
    val onPlayTrack: (String) -> Unit,
    val onPlayRelease: () -> Unit,
    val onShuffleRelease: () -> Unit,
    val onPlayReleaseNext: () -> Unit,
    val onAddReleaseToQueue: () -> Unit,
    val onRateAlbum: (BridgeStars?) -> Unit,
    /** What the items of a track's menu do. */
    val track: TrackActions,
)

/** The last page the album's reads answered, which the page keeps drawing while they answer another release. */
private class KeptPage {
    var page: AlbumPage? = null
}

/**
 * Album detail: the head, with a menu of the releases when the album has several, the selected release's tracks
 * grouped by side, and under the last track the release's details, whose names and works [detailsOpens] opens.
 */
@Composable
internal fun AlbumDetailScreen(
    session: OpenLibrary,
    albumId: String,
    initialReleaseId: String? = null,
    initialTrackId: String? = null,
    onBack: () -> Unit,
    backLabel: String,
    detailsOpens: DetailsOpens,
) {
    val queries = session.libraryQueries
    val head by queries.albumHead.state.collectAsState()
    val choices by queries.albumChoices.state.collectAsState()
    val release by queries.albumRelease.state.collectAsState()
    val trackList by queries.albumTrackList.state.collectAsState()
    var selectedReleaseId by remember(albumId, initialReleaseId) { mutableStateOf(initialReleaseId) }
    // The page scrolls to the track it opened at, not to it again on the release the person picks.
    var requestedTrackId by remember(albumId, initialTrackId) { mutableStateOf(initialTrackId) }
    val request =
        BridgeAlbumDetailRequest(albumId = albumId, chosenReleaseId = selectedReleaseId, trackId = requestedTrackId)
    val query = albumPageState(request, head, choices, release, trackList)
    // Picking another release keeps the last page until the new release's reads answer.
    val kept = remember(albumId) { KeptPage() }
    if (query is LiveQueryState.Answered) kept.page = query.value
    val detail = if (query is LiveQueryState.Waiting) kept.page else query.answer
    val heart = rememberAlbumHeart(session, albumId)
    val deletion =
        rememberPageDeletion<BridgeAlbum>(session, "delete album $albumId", rememberScreenScope(), onBack) {
            session.appHandle.deleteAlbum(albumId)
        }
    val track = rememberTrackActions(session)
    val unpin = rememberReleaseUnpin(session)
    val stars = detail?.rating as? BridgeAlbumRating.Stars
    var rating by remember(albumId, stars != null) { mutableStateOf(false) }
    ActivateAlbumQueries(session, request)

    val loadError = (query as? LiveQueryState.Failed)?.error?.let(LocalContext.current::displayError)
    val selectRelease: (String) -> Unit = {
        selectedReleaseId = it
        requestedTrackId = null
    }
    val loaded = detail?.let { loadedAlbum(session, it, heart, track, selectRelease) }
    val details = releaseDetails(session, detail?.shownRelease?.id)
    val retryDetails = session.libraryQueries.releaseDetails::retry
    AndroidDetailScreen(
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        actions = {
            if (loaded != null) {
                AlbumBarActions(
                    session = session,
                    detail = loaded.detail,
                    callbacks = loaded.callbacks,
                    deletion = deletion,
                    unpin = unpin,
                    shownRating = { loaded.shownRating.value },
                    onSetHearted = heart::choose,
                    onRate = { rating = true },
                )
            }
        },
    ) {
        AlbumPageOverlays(deletion, unpin)
        if (rating && stars != null && loaded != null) {
            AlbumRatingSheet(rating = stars, onRate = loaded.callbacks.onRateAlbum, onDismiss = { rating = false })
        }
        val placeholder = albumDetailPlaceholder(query, loadError)
        AlbumPageBody(session, loaded, DetailsRead(details, retryDetails), detailsOpens, placeholder)
    }
}

/** [detail] with the commands its page runs and the rating it shows. */
@Composable
private fun loadedAlbum(
    session: OpenLibrary,
    detail: AlbumPage,
    heart: AlbumHeartChoice,
    track: TrackActions,
    selectRelease: (String) -> Unit,
) = LoadedAlbum(
    detail,
    buildAlbumDetailCallbacks(session, detail.shownRelease, track, selectRelease),
    heart.rememberShownRating(detail.rating),
)

/** The album page below its bar: the [loaded] album, or the [placeholder] while there is none. */
@Composable
private fun ColumnScope.AlbumPageBody(
    session: OpenLibrary,
    loaded: LoadedAlbum?,
    details: DetailsRead,
    detailsOpens: DetailsOpens,
    placeholder: AlbumDetailPlaceholder,
) {
    Box(modifier = Modifier.weight(1f).fillMaxWidth()) {
        if (loaded == null) {
            AlbumDetailPlaceholderBox(placeholder = placeholder, onRetry = session.libraryQueries::retryAlbumPage)
        } else {
            AlbumLoaded(session, loaded, details, detailsOpens)
        }
    }
}

private class LoadedAlbum(
    val detail: AlbumPage,
    val callbacks: AlbumDetailCallbacks,
    val shownRating: State<BridgeAlbumRating>,
)

/** The album page's content for the [loaded] album. */
@Composable
private fun AlbumLoaded(
    session: OpenLibrary,
    loaded: LoadedAlbum,
    details: DetailsRead,
    detailsOpens: DetailsOpens,
) {
    val nowPlaying by session.playback.nowPlaying.collectAsState()
    val isPlaying by session.playback.isPlaying.collectAsState()
    AlbumDetailPage(
        detail = loaded.detail,
        cover = loaded.detail.shownRelease.cover,
        playback = AlbumPlaybackState(nowPlaying?.trackId, isPlaying),
        callbacks = loaded.callbacks,
        releaseDownloadControl = { rel -> ReleaseTransferLines(session = session, release = rel) },
        gallery = { releaseId -> rememberReleaseGalleryModel(session, releaseId).access },
        shownRating = { loaded.shownRating.value },
        details = details,
        detailsOpens = detailsOpens,
    )
}

/** The live read of the shown release's details, and what retries it after it fails. */
internal class DetailsRead(
    val state: State<LiveQueryState<BridgeReleaseDetails?>>,
    val retry: () -> Unit,
)

/**
 * The read of the details of the release [releaseId], live while the page shows it: it waits until it answers for
 * that release, and a release it finds no details for answers null.
 */
@Composable
private fun releaseDetails(
    session: OpenLibrary,
    releaseId: String?,
): State<LiveQueryState<BridgeReleaseDetails?>> {
    val store = session.libraryQueries.releaseDetails
    val query = store.state.collectAsState()
    if (releaseId != null) {
        LaunchedEffect(releaseId, session) { store.activate(releaseId) }
        DisposableEffect(releaseId, session) { onDispose { store.deactivate(releaseId) } }
    }
    // Read where the details draw, so a new answer redraws that block and not the page.
    return remember(query, releaseId) {
        derivedStateOf {
            val state = query.value
            if (state is LiveQueryState.Answered && state.value != null && state.value.releaseId != releaseId) {
                LiveQueryState.Waiting
            } else {
                state
            }
        }
    }
}

/**
 * The page activates its head for the album, its release choices and track list again with each
 * release the person picks, and the release read for the release the choices show; it deactivates
 * them when the page closes or shows another album.
 */
@Composable
private fun ActivateAlbumQueries(
    session: OpenLibrary,
    request: BridgeAlbumDetailRequest,
) {
    val queries = session.libraryQueries
    LaunchedEffect(request.albumId, session) { queries.albumHead.activate(request.albumId) }
    LaunchedEffect(request, session) {
        queries.albumChoices.activate(request)
        queries.albumRelease.activate(request)
        queries.albumTrackList.activate(request)
    }
    DisposableEffect(request.albumId, session) {
        onDispose {
            queries.albumHead.deactivate(request.albumId)
            queries.albumChoices.deactivate(request)
            queries.albumRelease.deactivate(request)
            queries.albumTrackList.deactivate(request)
        }
    }
}

/** What the page opens over its content: the delete and unpin confirmations and their errors. */
@Composable
private fun AlbumPageOverlays(
    deletion: PageDeletion<BridgeAlbum>,
    unpin: ReleaseUnpin,
) {
    PageDeletionShown(deletion) { _, onConfirm, onDismiss -> DeleteAlbumDialog(onConfirm, onDismiss) }
    ReleaseUnpinShown(unpin)
}

/** The page's commands, each run in the session, which shows a failure as a message. */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
private fun buildAlbumDetailCallbacks(
    session: OpenLibrary,
    release: BridgeRelease,
    track: TrackActions,
    selectRelease: (String) -> Unit,
): AlbumDetailCallbacks {
    fun runPlayReleaseCommand(
        operation: (BridgeRelease) -> String,
        startTrackId: String?,
        shuffled: Boolean,
    ) {
        session.messages.play(operation(release)) {
            session.appHandle.playRelease(release.id, startTrackId, shuffled)
        }
    }

    /** Adds the release to Up Next and shows a snackbar with the number of tracks the command added. */
    fun runReleaseTransportCommand(
        operation: String,
        command: suspend (String) -> UInt,
    ) {
        session.messages.perform("$operation ${release.id}") {
            session.playback.onTracksAdded(command(release.id).toInt())
        }
    }

    return AlbumDetailCallbacks(
        onSelectRelease = selectRelease,
        onPause = { session.playback.pause() },
        onResume = { session.playback.play() },
        onPlayTrack = { trackId ->
            runPlayReleaseCommand(
                operation = { "playRelease ${it.id} track $trackId" },
                startTrackId = trackId,
                shuffled = false,
            )
        },
        onPlayRelease = {
            runPlayReleaseCommand(
                operation = { "playRelease ${it.id}" },
                startTrackId = null,
                shuffled = false,
            )
        },
        onShuffleRelease = {
            runPlayReleaseCommand(
                operation = { "shuffleRelease ${it.id}" },
                startTrackId = null,
                shuffled = true,
            )
        },
        onPlayReleaseNext = {
            runReleaseTransportCommand("addReleaseNext", session.appHandle::addReleaseNext)
        },
        onAddReleaseToQueue = {
            runReleaseTransportCommand("addReleaseToQueue", session.appHandle::addReleaseToQueue)
        },
        onRateAlbum = { stars ->
            session.messages.perform("setRating album ${release.albumId}") {
                session.appHandle.setRating(BridgeRatingTarget.Album(release.albumId), stars)
            }
        },
        track = track,
    )
}

/**
 * The album page below its bar: [detail]'s blocks in the page's 16 dp column, then its tracks, then the release's
 * [details] across the screen's width. The list scrolls with [state].
 */
@Composable
internal fun AlbumDetailPage(
    detail: AlbumPage,
    cover: BridgeImageRef?,
    playback: AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    releaseDownloadControl: @Composable (BridgeRelease) -> Unit,
    gallery: @Composable (releaseId: String) -> GalleryAccess,
    shownRating: () -> BridgeAlbumRating,
    details: DetailsRead,
    detailsOpens: DetailsOpens,
    state: LazyListState = rememberLazyListState(),
    wording: DetailsWording = DetailsWording.Bridge,
) {
    val context = LocalContext.current
    val shown = detail.shownRelease

    // A release only another device holds can't play here: its words and info button stand where Play would.
    val playability = shown.playability
    var showWhere by remember { mutableStateOf(false) }
    if (showWhere && playability is BridgeReleasePlayability.OnOtherDevice) {
        UnplayableSheet(playability, onDismiss = { showWhere = false })
    }

    var showGallery by remember { mutableStateOf(false) }
    if (showGallery && shown.galleryItemCount > 0u) {
        AndroidLightbox(
            releaseId = shown.id,
            cover = cover,
            gallery = gallery(shown.id),
            onDismiss = { showGallery = false },
        )
    }

    val trackItems = remember(detail.trackGroups) { trackListItems(detail.trackGroups) }
    val positionColumnWidth =
        rememberPositionColumnWidth(detail.trackGroups.flatMap { group -> group.tracks.map { it.positionText } })
    val leadingBlocks =
        albumLeadingBlocks(
            detail = detail,
            cover = cover,
            callbacks = callbacks,
            releaseDownloadControl = releaseDownloadControl,
            shownRating = shownRating,
            onShowGallery = { showGallery = true },
            onShowWhere = { showWhere = true },
        )
    // The page's blocks, then the track list: core says which of the list's items is the revealed track.
    val revealed = detail.trackList.revealedTrack?.let { revealedItemIndex(detail.trackGroups, it) }
    LaunchedEffect(shown.id, revealed) {
        if (revealed != null) state.scrollToItem(leadingBlocks.size + revealed)
    }
    AndroidAlbumDetailContent(state) {
        leadingBlocks.forEach { block(it) }
        albumTrackGroups(trackItems, positionColumnWidth, playback, callbacks, context)
        item(key = "details") { ReleaseDetailsBlock(details, positionColumnWidth, detailsOpens, wording) }
    }
}

/** The release's details under the tracks: drawn once read, a notice with Retry when the read failed. */
@Composable
private fun ReleaseDetailsBlock(
    details: DetailsRead,
    positionColumnWidth: Dp,
    opens: DetailsOpens,
    wording: DetailsWording,
) {
    when (val state = details.state.value) {
        is LiveQueryState.Answered -> {
            state.value?.let { AndroidReleaseDetails(it, positionColumnWidth, opens, wording = wording) }
        }

        is LiveQueryState.Failed -> {
            LocalContext.current.displayError(state.error)?.let { error ->
                AndroidNotice(
                    error = error,
                    modifier = Modifier.padding(ThemeSpace.edge),
                    action = error.retryAction(onClick = details.retry),
                )
            }
        }

        LiveQueryState.Waiting -> {}
    }
}
