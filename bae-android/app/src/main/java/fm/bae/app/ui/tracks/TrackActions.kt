package fm.bae.app.ui.tracks

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.library
import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.components.TrackMenuActions
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.credits.TrackCreditsSheet
import fm.bae.app.ui.credits.TrackCreditsTarget
import fm.bae.app.ui.credits.rememberDetailsOpens
import fm.bae.app.ui.navigation.AlbumTarget
import fm.bae.app.ui.navigation.LocalCatalogOpens
import uniffi.bae_bridge_shared.BridgeListedTrack

/**
 * What the items every track menu shares do to a track, whichever list draws it: add it to the queue, to a playlist,
 * open its Credits, play its release from it and open its album. Each list adds its own Play and Remove to the menu it
 * builds with [menu].
 */
class TrackActions(
    private val onPlayNext: (trackId: String) -> Unit,
    private val onAddToQueue: (trackId: String) -> Unit,
    /**
     * Gives the command that opens the Add to playlist sheet, or null while the menu leaves the item out
     * (TrackPlaylistAdd.offered). A menu reads it as it composes, so it follows the playlists read.
     */
    private val addToPlaylist: () -> ((trackId: String) -> Unit)?,
    private val onCredits: (TrackCreditsTarget) -> Unit,
    private val onOpenAlbum: (AlbumTarget) -> Unit,
    private val onPlayRelease: (releaseId: String, trackId: String) -> Unit,
) {
    /** Plays [track]'s release from [track]. */
    fun playRelease(track: BridgeListedTrack) = onPlayRelease(track.display.releaseId, track.trackId)

    /** Opens [track]'s album at its release, scrolled to [track]. */
    fun openAlbum(track: BridgeListedTrack) = onOpenAlbum(track.albumTarget())

    /**
     * The menu of the track [trackId], titled [title]. [onPlay] is its Play, null when the menu has none, [album] is
     * where Go to album opens, null on the album page, and [removal] is the list's Remove.
     */
    fun menu(
        trackId: String,
        title: String,
        onPlay: (() -> Unit)?,
        album: AlbumTarget? = null,
        removal: TrackRemoval? = null,
    ) = TrackMenuActions(
        onPlay = onPlay,
        onPlayNext = { onPlayNext(trackId) },
        onAddToQueue = { onAddToQueue(trackId) },
        onAddToPlaylist = addToPlaylist()?.let { add -> { add(trackId) } },
        onCredits = { onCredits(TrackCreditsTarget(trackId, title)) },
        onGoToAlbum = album?.let { target -> { onOpenAlbum(target) } },
        removal = removal,
    )

    /** The menu of [track], a library track a list gives as every list does. */
    fun menu(
        track: BridgeListedTrack,
        onPlay: (() -> Unit)?,
        removal: TrackRemoval? = null,
    ) = menu(
        trackId = track.trackId,
        title = track.display.title,
        onPlay = onPlay,
        album = track.albumTarget(),
        removal = removal,
    )
}

/**
 * The menu of the playing track [nowPlaying], on every surface that shows it: Play next, Add to queue, Add to
 * playlist…, Credits and Go to album, with no Play and no Remove. A track the library no longer holds has none.
 */
fun TrackActions.nowPlayingMenu(nowPlaying: NowPlaying): TrackMenuActions? {
    val shown = nowPlaying.display.library ?: return null
    return menu(
        trackId = nowPlaying.trackId,
        title = shown.title,
        onPlay = null,
        album = AlbumTarget(shown.albumId, shown.releaseId, nowPlaying.trackId),
    )
}

/**
 * The [TrackActions] of a screen that lists tracks, wired to [session], with the sheets they open: the Add to playlist
 * choice and a track's Credits. A page opened by one of them ([afterOpening] runs after it opens) is pushed on the
 * library's stack, as [LocalCatalogOpens] says.
 */
@Composable
fun rememberTrackActions(
    session: OpenLibrary,
    afterOpening: () -> Unit = {},
): TrackActions {
    val opens = LocalCatalogOpens.current
    val latestAfterOpening by rememberUpdatedState(afterOpening)
    val adding = rememberTrackPlaylistAdd(session)
    TrackPlaylistAddShown(session, adding)
    var creditsFor by remember { mutableStateOf<TrackCreditsTarget?>(null) }
    val creditsOpens =
        rememberDetailsOpens(
            openPerson = {
                opens.person(it)
                latestAfterOpening()
            },
            openWork = {
                opens.work(it)
                latestAfterOpening()
            },
        )
    creditsFor?.let { TrackCreditsSheet(session, it, creditsOpens, onDismiss = { creditsFor = null }) }
    return remember(session, adding, opens) {
        TrackActions(
            onPlayNext = { session.runTrackQueueCommand(it, "addNext", session.appHandle.playbackArea::addNext) },
            onAddToQueue = {
                session.runTrackQueueCommand(it, "addToQueue", session.appHandle.playbackArea::addToQueue)
            },
            addToPlaylist = { if (adding.offered) adding::ask else null },
            onCredits = { creditsFor = it },
            onOpenAlbum = {
                opens.album(it)
                latestAfterOpening()
            },
            onPlayRelease = { releaseId, trackId ->
                session.messages.play("playRelease $releaseId track $trackId") {
                    session.appHandle.playbackArea.playRelease(releaseId, trackId, false)
                }
            },
        )
    }
}

/** The album [this] track is on, at its release and the track. */
private fun BridgeListedTrack.albumTarget() = AlbumTarget(display.albumId, display.releaseId, trackId)
