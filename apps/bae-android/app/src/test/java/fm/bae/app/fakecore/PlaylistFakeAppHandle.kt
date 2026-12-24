package fm.bae.app.fakecore

import fm.bae.app.OpenLibraryHandle
import uniffi.bae_bridge_playlists.BridgeEntryPlace
import uniffi.bae_bridge_playlists.BridgeInsertPlace
import uniffi.bae_bridge_playlists.BridgePlaylistCard
import uniffi.bae_bridge_playlists.BridgePlaylists
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_playlists.CanCreatePlaylistSubscription
import uniffi.bae_bridge_playlists.NoHandle
import uniffi.bae_bridge_playlists.PlaylistAddTargetsSubscription
import uniffi.bae_bridge_playlists.PlaylistEntriesSubscription
import uniffi.bae_bridge_playlists.PlaylistHeadSubscription
import uniffi.bae_bridge_playlists.PlaylistsEmptySubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeTrackList

/** The bridge handle's playlist calls, which go to the [FakePlaylists] a test gives it. */
internal abstract class PlaylistFakeAppHandle(
    private val playlists: FakePlaylists = FakePlaylists(),
) : OpenLibraryHandle {
    override fun playlists(): BridgePlaylists = playlists
}

/** The bridge's playlist calls: the list of playlists sends nothing, and no test fakes the rest. */
internal open class FakePlaylists(
    private val line: AnswerLine? = null,
) : BridgePlaylists(NoHandle) {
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

    override fun subscribePlaylistAddTargets(): PlaylistAddTargetsSubscription = FakePlaylistAddTargetsSubscription(line)

    override fun subscribeCanCreatePlaylist(): CanCreatePlaylistSubscription = FakeCanCreatePlaylistSubscription(line)

    override fun subscribePlaylists(): PlaylistsSubscription = FakePlaylistsSubscription(line)

    override fun subscribePlaylistsEmpty(own: Boolean): PlaylistsEmptySubscription = FakePlaylistsEmptySubscription(line)
}
