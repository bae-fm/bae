package fm.bae.app.playback

import uniffi.bae_bridge.BridgeEntryPlace
import uniffi.bae_bridge.BridgeInsertPlace
import uniffi.bae_bridge.BridgeSharing
import uniffi.bae_bridge.CanCreatePlaylistSubscription
import uniffi.bae_bridge.PlaylistAddTargetsSubscription
import uniffi.bae_bridge.PlaylistCountSubscription
import uniffi.bae_bridge.PlaylistEntriesSubscription
import uniffi.bae_bridge.PlaylistHeadSubscription
import uniffi.bae_bridge.PlaylistsSubscription
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeTrackList

/** The bridge handle's playlist calls: the list of playlists sends nothing, and no test fakes the rest. */
internal abstract class PlaylistFakeAppHandle : EditionFakeAppHandle() {
    override suspend fun appendPickedToPlaylist(
        playlist: String,
        list: BridgeTrackList,
        trackIds: List<String>,
    ): Unit = unfaked("appendPickedToPlaylist")

    override suspend fun appendPlaylistEntry(
        playlist: String,
        track: String,
    ): String = unfaked("appendPlaylistEntry")

    override suspend fun appendTracksToPlaylist(
        playlist: String,
        trackIds: List<String>,
    ): Unit = unfaked("appendTracksToPlaylist")

    override suspend fun createPlaylist(
        name: String,
        sharing: BridgeSharing,
        trackIds: List<String>,
    ): String = unfaked("createPlaylist")

    override suspend fun createPlaylistOfPicked(
        list: BridgeTrackList,
        name: String,
        sharing: BridgeSharing,
        trackIds: List<String>,
    ): String = unfaked("createPlaylistOfPicked")

    override suspend fun editPlaylist(
        id: String,
        name: String,
        sharing: BridgeSharing,
    ) {
        unfaked("editPlaylist")
    }

    override suspend fun deletePlaylist(id: String) {
        unfaked("deletePlaylist")
    }

    override suspend fun playPlaylist(
        playlistId: String,
        startPositionId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome = unfaked("playPlaylist")

    override suspend fun removePlaylistEntry(
        playlist: String,
        position: String,
    ) {
        unfaked("removePlaylistEntry")
    }

    override suspend fun insertTracksIntoPlaylist(
        playlist: String,
        trackIds: List<String>,
        place: BridgeInsertPlace,
    ): Unit = unfaked("insertTracksIntoPlaylist")

    override suspend fun movePlaylistEntry(
        playlist: String,
        position: String,
        place: BridgeEntryPlace,
    ) {
        unfaked("movePlaylistEntry")
    }

    override fun subscribePlaylistHead(): PlaylistHeadSubscription = unfaked("subscribePlaylistHead")

    override fun subscribePlaylistEntries(): PlaylistEntriesSubscription = unfaked("subscribePlaylistEntries")

    override fun subscribePlaylistAddTargets(): PlaylistAddTargetsSubscription = FakePlaylistAddTargetsSubscription()

    override fun subscribeCanCreatePlaylist(): CanCreatePlaylistSubscription = FakeCanCreatePlaylistSubscription()

    override fun subscribePlaylists(): PlaylistsSubscription = FakePlaylistsSubscription()

    override fun subscribePlaylistCount(own: Boolean): PlaylistCountSubscription = FakePlaylistCountSubscription()
}
