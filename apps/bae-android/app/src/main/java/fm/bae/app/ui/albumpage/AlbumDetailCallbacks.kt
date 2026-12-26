package fm.bae.app.ui.albumpage

import fm.bae.app.session.OpenLibrary
import fm.bae.app.ui.tracks.TrackActions
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_settings.BridgeRatingTarget

/** The page's commands, each run in the session, which shows a failure as a message. */
@androidx.annotation.OptIn(androidx.media3.common.util.UnstableApi::class)
internal fun buildAlbumDetailCallbacks(
    session: OpenLibrary,
    release: BridgeRelease,
    track: TrackActions,
    selectRelease: (String) -> Unit,
): AlbumDetailCallbacks {
    fun runPlayReleaseCommand(
        operation: String,
        startTrackId: String?,
        shuffled: Boolean,
    ) {
        val about = if (startTrackId == null) release.id else "${release.id} track $startTrackId"
        session.messages.play(operation, about) {
            session.appHandle.playbackArea.playRelease(release.id, startTrackId, shuffled)
        }
    }

    /** Adds the release to Up Next and shows a snackbar with the number of tracks the command added. */
    fun runReleaseTransportCommand(
        operation: String,
        command: suspend (String) -> UInt,
    ) {
        session.messages.perform(operation, about = release.id) {
            session.playback.onTracksAdded(command(release.id).toInt())
        }
    }

    return AlbumDetailCallbacks(
        onSelectRelease = selectRelease,
        onPause = { session.playback.pause() },
        onResume = { session.playback.play() },
        onPlayTrack = { trackId ->
            runPlayReleaseCommand(
                operation = "playRelease",
                startTrackId = trackId,
                shuffled = false,
            )
        },
        onPlayRelease = {
            runPlayReleaseCommand(
                operation = "playRelease",
                startTrackId = null,
                shuffled = false,
            )
        },
        onShuffleRelease = {
            runPlayReleaseCommand(
                operation = "shuffleRelease",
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
            session.messages.perform("setRating album", about = release.albumId) {
                session.appHandle.settingsArea.setRating(BridgeRatingTarget.Album(release.albumId), stars)
            }
        },
        track = track,
    )
}
