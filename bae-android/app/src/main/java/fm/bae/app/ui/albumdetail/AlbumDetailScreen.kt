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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Dp
import fm.bae.app.data.LiveQueryState
import fm.bae.app.data.answer
import fm.bae.app.displayError
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.appearance.ThemeSpace
import fm.bae.app.ui.components.AndroidDetailScreen
import fm.bae.app.ui.components.BarPicture
import fm.bae.app.ui.components.BarSubject
import fm.bae.app.ui.components.PageDeletion
import fm.bae.app.ui.components.PageDeletionShown
import fm.bae.app.ui.components.rememberPageDeletion
import fm.bae.app.ui.components.rememberPositionColumnWidth
import fm.bae.app.ui.credits.DetailsOpens
import fm.bae.app.ui.playback.AndroidNowPlayingBarContainer
import fm.bae.app.ui.rememberScreenScope
import fm.bae.app.ui.tracks.TrackActions
import fm.bae.app.ui.tracks.rememberTrackActions
import fm.bae.app.ui.work.countsLayout
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumRating
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleasePlayability
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_settings.BridgeRatingTarget
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeStars

data class AlbumPlaybackState(
    val currentTrackId: String?,
    val isPlaying: Boolean,
)

data class AlbumDetailCallbacks(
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

/** The page the album shows: the last page the reads answered while they answer another release. */
@Composable
private fun rememberShownPage(
    albumId: String,
    query: LiveQueryState<AlbumPage?>,
): AlbumPage? {
    val kept = remember(albumId) { KeptPage() }
    if (query is LiveQueryState.Answered) kept.page = query.value
    return if (query is LiveQueryState.Waiting) kept.page else query.answer
}

/**
 * Album detail: the head, with a menu of the releases when the album has several, the selected release's transfer
 * lines and tracks grouped by side, and under the last track the release's details, whose names and works
 * [detailsOpens] opens.
 */
@Composable
fun AlbumDetailScreen(
    session: OpenLibrary,
    albumId: String,
    modifier: Modifier = Modifier,
    initialReleaseId: String? = null,
    initialTrackId: String? = null,
    onBack: () -> Unit,
    backLabel: String,
    detailsOpens: DetailsOpens,
) {
    var selectedReleaseId by remember(albumId, initialReleaseId) { mutableStateOf(initialReleaseId) }
    // The page scrolls to the track it opened at, not to it again on the release the person picks.
    var requestedTrackId by remember(albumId, initialTrackId) { mutableStateOf(initialTrackId) }
    val request =
        BridgeAlbumDetailRequest(albumId = albumId, chosenReleaseId = selectedReleaseId, trackId = requestedTrackId)
    val query = collectAlbumPage(session.libraryQueries, albumId, request).value
    val detail = rememberShownPage(albumId, query)
    val heart = rememberAlbumHeart(session, albumId)
    val deletion =
        rememberPageDeletion<BridgeAlbum>(session.errors, "delete album $albumId", rememberScreenScope(), onBack) {
            session.appHandle.albumsArea.deleteAlbum(albumId)
        }
    val shownAlbum = rememberUpdatedState(detail?.album)
    val askToDelete: () -> Unit =
        remember(deletion) {
            { deletion.ask(checkNotNull(shownAlbum.value) { "Delete was asked for album $albumId before the page loaded" }) }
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
    val reads = releaseReads(session, detail?.shownRelease?.id)
    AndroidDetailScreen(
        modifier = modifier.countsLayout("AlbumDetailScreen"),
        onBack = onBack,
        backLabel = backLabel,
        nowPlayingBar = { AndroidNowPlayingBarContainer(session = session) },
        barSubject =
            rememberUpdatedState(detail?.let { BarSubject(it.album.title, BarPicture.Cover(it.shownRelease.cover)) }),
        actions = {
            if (loaded != null) {
                val shownRating = loaded.shownRating
                AlbumBarActions(
                    session = session,
                    albumId = albumId,
                    releaseId = loaded.detail.shownRelease.id,
                    offersPlayback = loaded.detail.shownRelease.offersPlayback,
                    canBecomePrimary = loaded.detail.shownReleaseCanBecomePrimary,
                    callbacks = loaded.callbacks,
                    storage = reads.storage.state,
                    unpin = unpin,
                    onDelete = askToDelete,
                    shownRating = { shownRating.value },
                    onSetHearted = heart::choose,
                    onRate = { rating = true },
                )
            }
        },
    ) { listState ->
        AlbumPageOverlays(deletion, unpin)
        if (rating && stars != null && loaded != null) {
            AlbumRatingSheet(rating = stars, onRate = loaded.callbacks.onRateAlbum, onDismiss = { rating = false })
        }
        AlbumPageBody(session, loaded, reads, detailsOpens, listState, albumDetailPlaceholder(query, loadError))
    }
}

/**
 * [detail] with the commands its page runs and the rating it shows, kept while they stay the same: the page below
 * runs again only for another page or another release's commands.
 */
@Composable
private fun loadedAlbum(
    session: OpenLibrary,
    detail: AlbumPage,
    heart: AlbumHeartChoice,
    track: TrackActions,
    selectRelease: (String) -> Unit,
): LoadedAlbum {
    val release = detail.shownRelease
    val callbacks =
        remember(session, release.id, release.albumId, track, selectRelease) {
            buildAlbumDetailCallbacks(session, release, track, selectRelease)
        }
    val shownRating = heart.rememberShownRating(detail.rating)
    return remember(detail, callbacks, shownRating) { LoadedAlbum(detail, callbacks, shownRating) }
}

/** The album page below its bar: the [loaded] album, or the [placeholder] while there is none. */
@Composable
private fun ColumnScope.AlbumPageBody(
    session: OpenLibrary,
    loaded: LoadedAlbum?,
    reads: ReleaseReads,
    detailsOpens: DetailsOpens,
    listState: LazyListState,
    placeholder: AlbumDetailPlaceholder,
) {
    Box(modifier = Modifier.weight(1f).fillMaxWidth().countsLayout("AlbumPageBody")) {
        if (loaded == null) {
            AlbumDetailPlaceholderBox(placeholder = placeholder, onRetry = session.libraryQueries::retryAlbumPage)
        } else {
            AlbumLoaded(session, loaded, reads, detailsOpens, listState)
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
    reads: ReleaseReads,
    detailsOpens: DetailsOpens,
    listState: LazyListState,
) {
    val nowPlaying = session.playback.nowPlaying.collectAsState()
    val isPlaying = session.playback.isPlaying.collectAsState()
    // Taken out of [loaded], so the rating line's read stays the same lambda as the page changes.
    val shownRating = loaded.shownRating
    AlbumDetailPage(
        detail = loaded.detail,
        cover = loaded.detail.shownRelease.cover,
        playback = { AlbumPlaybackState(nowPlaying.value?.trackId, isPlaying.value) },
        callbacks = loaded.callbacks,
        storage = reads.storage,
        releaseDownloadControl = { storage ->
            ReleaseTransferLines(session = session, releaseId = loaded.detail.shownRelease.id, storage = storage)
        },
        gallery = { releaseId -> rememberReleaseGalleryModel(session, releaseId).access },
        shownRating = { shownRating.value },
        details = reads.details,
        detailsOpens = detailsOpens,
        modifier = Modifier.countsLayout("AlbumLoaded"),
        state = listState,
    )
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
            session.appHandle.playbackArea.playRelease(release.id, startTrackId, shuffled)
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
            runReleaseTransportCommand("addReleaseNext", session.appHandle.playbackArea::addReleaseNext)
        },
        onAddReleaseToQueue = {
            runReleaseTransportCommand("addReleaseToQueue", session.appHandle.playbackArea::addReleaseToQueue)
        },
        onRateAlbum = { stars ->
            session.messages.perform("setRating album ${release.albumId}") {
                session.appHandle.settingsArea.setRating(BridgeRatingTarget.Album(release.albumId), stars)
            }
        },
        track = track,
    )
}

/**
 * The album page below its bar: [detail]'s blocks in the page's 16 dp column, then its tracks, then the release's
 * [details] across the screen's width. The list scrolls with [state]. Each track row reads [playback] itself, so a
 * change of what plays redraws the rows whose mark changes and not the page.
 */
@Composable
fun AlbumDetailPage(
    detail: AlbumPage,
    cover: BridgeImageRef?,
    playback: () -> AlbumPlaybackState,
    callbacks: AlbumDetailCallbacks,
    storage: StorageRead,
    releaseDownloadControl: @Composable (BridgeReleaseStorageBand) -> Unit,
    gallery: @Composable (releaseId: String) -> GalleryAccess,
    shownRating: () -> BridgeAlbumRating,
    details: DetailsRead,
    detailsOpens: DetailsOpens,
    modifier: Modifier = Modifier,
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
        AndroidLightboxDialog(
            releaseId = shown.id,
            cover = cover,
            gallery = gallery(shown.id),
            onDismiss = { showGallery = false },
        )
    }

    val trackItems = remember(detail.trackGroups) { trackListItems(detail.trackGroups) }
    val positionColumnWidth =
        rememberPositionColumnWidth(detail.trackGroups.flatMap { group -> group.tracks.map { it.positionText } })
    // The page's blocks, then the track list: core says which of the list's items is the revealed track.
    val revealed = detail.trackList.revealedItemIndex?.toInt()
    LaunchedEffect(shown.id, revealed) {
        if (revealed != null) state.scrollToItem(LEADING_ITEMS + revealed)
    }
    AndroidAlbumDetailContent(state, modifier = modifier.countsLayout("AlbumDetailPage")) {
        block {
            AlbumHeaderBlock(
                detail = detail,
                cover = cover,
                callbacks = callbacks,
                shownRating = shownRating,
                onShowGallery = { showGallery = true },
                onShowWhere = { showWhere = true },
            )
        }
        item(key = "transfers") { TransferLinesBlock(storage, releaseDownloadControl) }
        albumTrackGroups(trackItems, positionColumnWidth, playback, callbacks, context)
        // The boards leave the page's edge space between the tracks and the details under them.
        item(key = "details") {
            Box(modifier = Modifier.padding(top = ThemeSpace.edge)) {
                ReleaseDetailsBlock(details, positionColumnWidth, detailsOpens, wording)
            }
        }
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
            state.value?.let {
                AndroidReleaseDetails(
                    it,
                    positionColumnWidth,
                    opens,
                    modifier = Modifier.countsLayout("ReleaseDetailsBlock"),
                    wording = wording,
                )
            }
        }

        is LiveQueryState.Failed -> {
            ReadFailure(state.error, details.retry, modifier = Modifier.countsLayout("ReleaseDetailsBlock"))
        }

        LiveQueryState.Waiting -> {}
    }
}
