package fm.bae.app.fakecore

import fm.bae.app.LONG_PLAYLIST
import fm.bae.app.SHORT_PLAYLIST
import fm.bae.app.TWELVE_DISC_ALBUM
import fm.bae.app.creditLineNamed
import fm.bae.app.twelveDiscTrack
import fm.bae.app.ui.PreviewData
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeTrackDisplay
import uniffi.bae_bridge_shared.BridgeTrackRating

/** The tracks and playlists of the run library, as the bridge's own records. */
internal object RunLibrary {
    const val ALBUM_ID = "run-album"

    /** The release the album plays: [fm.bae.app.BridgeFixtures.album] names it after the album. */
    const val RELEASE_ID = "rel-$ALBUM_ID"

    /** How many tracks each disc of the album holds, in the order of the discs. */
    val DISCS = listOf(16, 14, 13, 14, 10, 9, 13, 13, 11, 10, 11, 13)

    private const val TRACK_DURATION_MS = 214_000uL

    fun trackId(
        disc: Int,
        number: Int,
    ): String = "run-track-$disc-$number"

    /** The track of the album on [disc] at [number], as a list of tracks shows it. */
    fun track(
        disc: Int,
        number: Int,
    ): BridgeListedTrack =
        BridgeListedTrack(
            trackId = trackId(disc, number),
            display =
                BridgeTrackDisplay(
                    title = twelveDiscTrack(disc, number),
                    artistLine = creditLineNamed("Artist"),
                    albumId = ALBUM_ID,
                    releaseId = RELEASE_ID,
                    albumTitle = TWELVE_DISC_ALBUM,
                    coverImage = null,
                ),
            durationClock = PreviewData.durationClock(TRACK_DURATION_MS),
            durationMs = TRACK_DURATION_MS,
            rating = BridgeTrackRating.Hidden,
        )

    /** The album's tracks in the order it plays them. */
    val tracks: List<BridgeListedTrack> =
        DISCS.flatMapIndexed { disc, count -> (1..count).map { number -> track(disc + 1, number) } }

    /** The playlist of [LONG_PLAYLIST]: the first three tracks of the album. */
    fun longPlaylist(): PlaylistRecord =
        PlaylistRecord("run-playlist-long", LONG_PLAYLIST, BridgeSharing.PRIVATE, (1..3).map { track(1, it) })

    /** The playlist of [SHORT_PLAYLIST]: the album's first track. */
    fun shortPlaylist(): PlaylistRecord =
        PlaylistRecord("run-playlist-short", SHORT_PLAYLIST, BridgeSharing.PRIVATE, listOf(track(1, 1)))
}
