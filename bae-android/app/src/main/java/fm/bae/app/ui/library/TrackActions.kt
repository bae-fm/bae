package fm.bae.app.ui.library

import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import fm.bae.app.OpenLibrary
import fm.bae.app.playback.NowPlaying
import fm.bae.app.playback.library
import fm.bae.app.ui.albumdetail.TrackCreditsSheet
import fm.bae.app.ui.albumdetail.TrackCreditsTarget
import fm.bae.app.ui.albumdetail.rememberDetailsOpens
import fm.bae.app.ui.components.TrackMenuActions
import fm.bae.app.ui.components.TrackRemoval
import fm.bae.app.ui.runTrackQueueCommand
import uniffi.bae_bridge.BridgeListedTrack
import uniffi.bae_bridge.BridgePersonLink

/**
 * What a track's menu opens, pushed on the library's stack: an album, optionally at one of its releases, a work or
 * a person. [LocalCatalogOpens] gives every list its own. Outside the library's stack, in a test or a shot, nothing
 * opens.
 */
internal class CatalogOpens(
    val album: (albumId: String, releaseId: String?) -> Unit,
    val work: (workId: String) -> Unit,
    val person: (BridgePersonLink) -> Unit,
) {
    companion object {
        val None = CatalogOpens(album = { _, _ -> }, work = {}, person = {})
    }
}

internal val LocalCatalogOpens = staticCompositionLocalOf { CatalogOpens.None }

/**
 * What the items every track menu shares do to a track, whichever list draws it: add it to the queue, to a playlist,
 * open its Credits, play its release from it and open its album. Each list adds its own Play and Remove to the menu it
 * builds with [menu].
 */
internal class TrackActions(
    private val onPlayNext: (trackId: String) -> Unit,
    private val onAddToQueue: (trackId: String) -> Unit,
    /**
     * Gives the command that opens the Add to playlist sheet, or null while the menu leaves the item out
     * (TrackPlaylistAdd.offered). A menu reads it as it composes, so it follows the playlists read.
     */
    private val addToPlaylist: () -> ((trackId: String) -> Unit)?,
    private val onCredits: (TrackCreditsTarget) -> Unit,
    private val onOpenAlbum: (albumId: String, releaseId: String?) -> Unit,
    private val onPlayRelease: (releaseId: String, trackId: String) -> Unit,
) {
    /** Plays [track]'s release from [track]. */
    fun playRelease(track: BridgeListedTrack) = onPlayRelease(track.display.releaseId, track.trackId)

    /** Opens [track]'s album at the release [track] is on. */
    fun openAlbum(track: BridgeListedTrack) = onOpenAlbum(track.display.albumId, track.display.releaseId)

    /**
     * The menu of the track [trackId], titled [title]. [onPlay] is its Play, null when the menu has none, [album] is
     * where Go to album opens, null on the album page, and [removal] is the list's Remove.
     */
    fun menu(
        trackId: String,
        title: String,
        onPlay: (() -> Unit)?,
        album: AlbumPlace? = null,
        removal: TrackRemoval? = null,
    ) = TrackMenuActions(
        onPlay = onPlay,
        onPlayNext = { onPlayNext(trackId) },
        onAddToQueue = { onAddToQueue(trackId) },
        onAddToPlaylist = addToPlaylist()?.let { add -> { add(trackId) } },
        onCredits = { onCredits(TrackCreditsTarget(trackId, title)) },
        onGoToAlbum = album?.let { place -> { onOpenAlbum(place.albumId, place.releaseId) } },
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
        album = AlbumPlace(track.display.albumId, track.display.releaseId),
        removal = removal,
    )
}

/**
 * The menu of the playing track [nowPlaying], on every surface that shows it: Play next, Add to queue, Add to
 * playlist…, Credits and Go to album, with no Play and no Remove. A track the library no longer holds has none.
 */
internal fun TrackActions.nowPlayingMenu(nowPlaying: NowPlaying): TrackMenuActions? {
    val shown = nowPlaying.display.library ?: return null
    return menu(
        trackId = nowPlaying.trackId,
        title = shown.title,
        onPlay = null,
        album = AlbumPlace(shown.albumId, shown.releaseId),
    )
}

/** Where Go to album opens: the album, at the release the track is on. */
internal class AlbumPlace(
    val albumId: String,
    val releaseId: String?,
)

/**
 * The [TrackActions] of a screen that lists tracks, wired to [session], with the sheets they open: the Add to playlist
 * choice and a track's Credits. A page opened by one of them ([afterOpening] runs after it opens) is pushed on the
 * library's stack, as [LocalCatalogOpens] says.
 */
@Composable
internal fun rememberTrackActions(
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
            onPlayNext = { session.runTrackQueueCommand(it, "addNext", session.appHandle::addNext) },
            onAddToQueue = { session.runTrackQueueCommand(it, "addToQueue", session.appHandle::addToQueue) },
            addToPlaylist = { if (adding.offered) adding::ask else null },
            onCredits = { creditsFor = it },
            onOpenAlbum = { albumId, releaseId ->
                opens.album(albumId, releaseId)
                latestAfterOpening()
            },
            onPlayRelease = { releaseId, trackId ->
                session.messages.play("playRelease $releaseId track $trackId") {
                    session.appHandle.playRelease(releaseId, trackId, false)
                }
            },
        )
    }
}
