package fm.bae.app.fakecore

import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_shared.BridgeCurrentTrackState

/** The track the fake player names, and whether it loads, plays or is paused: the fact core's track-list reads join. */
internal data class FakeCurrentTrack(
    val trackId: String,
    val state: BridgeCurrentTrackState,
)

/** The mark of [trackId]'s row: the player's state for the current track, none for every other row. */
internal fun FakeCurrentTrack?.markOf(trackId: String): BridgeCurrentTrackState? = this?.takeIf { it.trackId == trackId }?.state

/** The track list with each row marked as core's read marks it while [current] plays. */
internal fun BridgeAlbumTrackList.marked(current: FakeCurrentTrack?): BridgeAlbumTrackList =
    copy(
        trackGroups =
            trackGroups.map { group ->
                group.copy(tracks = group.tracks.map { track -> track.copy(current = current.markOf(track.id)) })
            },
    )
