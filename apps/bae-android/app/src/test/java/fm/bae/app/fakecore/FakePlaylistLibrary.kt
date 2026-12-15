package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playlists.BridgeCanCreatePlaylist
import uniffi.bae_bridge_playlists.BridgeEntryPlace
import uniffi.bae_bridge_playlists.BridgePlaylistEntriesSnapshot
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_playlists.BridgePlaylistHeadSnapshot
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_playlists.BridgeSharing
import uniffi.bae_bridge_playlists.CanCreatePlaylistSubscription
import uniffi.bae_bridge_playlists.PlaylistAddTargetsSubscription
import uniffi.bae_bridge_playlists.PlaylistCountSubscription
import uniffi.bae_bridge_playlists.PlaylistEntriesSubscription
import uniffi.bae_bridge_playlists.PlaylistHeadSubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_playlists.NoHandle as PlaylistsNoHandle

/** A playlist the fake core holds: its tracks, in order, each as one entry of the playlist. */
internal data class PlaylistRecord(
    val id: String,
    val name: String,
    val sharing: BridgeSharing,
    val tracks: List<BridgeListedTrack>,
)

/** A call to the playlists area that changes what it holds or plays, as the app made it. */
internal sealed interface PlaylistCall {
    data class Play(
        val playlistId: String,
        val startPositionId: String?,
        val shuffle: Boolean,
    ) : PlaylistCall

    data class RemoveEntry(
        val playlist: String,
        val position: String,
    ) : PlaylistCall

    data class MoveEntry(
        val playlist: String,
        val position: String,
        val place: BridgeEntryPlace,
    ) : PlaylistCall

    data class Edit(
        val id: String,
        val name: String,
        val sharing: BridgeSharing,
    ) : PlaylistCall

    data class Delete(
        val id: String,
    ) : PlaylistCall

    data class AppendEntry(
        val playlist: String,
        val track: String,
    ) : PlaylistCall

    data class Create(
        val name: String,
        val sharing: BridgeSharing,
        val trackIds: List<String>,
    ) : PlaylistCall
}

/**
 * The playlists of a library, as the bridge's playlists area answers for the person who owns them all: the list, its
 * count, each playlist's head and entries. A call that changes a playlist changes what the fake holds and delivers
 * each read it reaches, once, when the read's value differs from the one it last delivered, as core's live queries do.
 * A play starts [player].
 */
internal class FakePlaylistLibrary(
    private val line: AnswerLine?,
    initial: List<PlaylistRecord>,
    private val player: FakePlayer,
) : FakePlaylists(line) {
    private val lock = Any()
    private var playlists = initial
    private var created = 0
    private val rowsRead = Delivery<List<BridgePlaylistListRow>>().also { it.publish(rows()) }
    private val countRead = Delivery<ULong>().also { it.publish(playlists.size.toULong()) }

    /** The calls the app made that change or play a playlist, in order. */
    val calls = mutableListOf<PlaylistCall>()

    private val headReads = mutableListOf<FakePlaylistHeadRead>()
    private val entryReads = mutableListOf<FakePlaylistEntriesRead>()

    private fun record(id: String): PlaylistRecord? = playlists.firstOrNull { it.id == id }

    private fun card(record: PlaylistRecord) =
        BridgeFixtures.playlistCard(record.id, record.name, record.sharing, trackCount = record.tracks.size.toULong())

    private fun head(record: PlaylistRecord) =
        BridgeFixtures.playlistHead(
            BridgeFixtures.playlistSummary(record.id, record.name, record.sharing, trackCount = record.tracks.size.toULong()),
            empty = record.tracks.isEmpty(),
        )

    private fun positionId(
        record: PlaylistRecord,
        track: BridgeListedTrack,
    ) = "position-${record.id}-${track.trackId}"

    private fun entries(record: PlaylistRecord): List<BridgePlaylistEntryRow> =
        record.tracks.mapIndexed { place, track ->
            BridgePlaylistEntryRow(
                positionId = positionId(record, track),
                track = track,
                number = (place + 1).toULong(),
                canMoveUp = place > 0,
                canMoveDown = place < record.tracks.lastIndex,
            )
        }

    private fun rows() = playlists.map { BridgePlaylistListRow(playlist = card(it), yours = true) }

    /** Deliver each read the change reached. */
    private fun changed() {
        rowsRead.publish(rows())
        countRead.publish(playlists.size.toULong())
        headReads.forEach { it.read.reload() }
        entryReads.forEach { it.read.reload() }
    }

    private fun change(
        call: PlaylistCall,
        edit: (List<PlaylistRecord>) -> List<PlaylistRecord>,
    ) = synchronized(lock) {
        calls += call
        playlists = edit(playlists)
        changed()
    }

    override fun subscribePlaylists(): PlaylistsSubscription =
        synchronized(lock) { FakePlaylistsSubscription(line).also { rowsRead.add(it::deliver) } }

    override fun subscribePlaylistCount(own: Boolean): PlaylistCountSubscription =
        synchronized(lock) { FakePlaylistCountSubscription(line).also { countRead.add(it::deliver) } }

    override fun subscribeCanCreatePlaylist(): CanCreatePlaylistSubscription =
        FakeCanCreatePlaylistSubscription(line).also { it.deliver(BridgeCanCreatePlaylist(canCreate = true)) }

    override fun subscribePlaylistAddTargets(): PlaylistAddTargetsSubscription =
        FakePlaylistAddTargetsSubscription(line).also { it.deliver(synchronized(lock) { playlists.map(::card) }) }

    override fun subscribePlaylistHead(): PlaylistHeadSubscription =
        synchronized(lock) {
            FakePlaylistHeadRead(FakeDetailRead(line) { id -> synchronized(lock) { record(id)?.let(::head) } }).also { headReads += it }
        }

    override fun subscribePlaylistEntries(): PlaylistEntriesSubscription =
        synchronized(lock) {
            FakePlaylistEntriesRead(FakeDetailRead(line) { id -> synchronized(lock) { record(id)?.let(::entries) } }).also {
                entryReads +=
                    it
            }
        }

    override suspend fun playPlaylist(
        playlistId: String,
        startPositionId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        val playing =
            synchronized(lock) {
                calls += PlaylistCall.Play(playlistId, startPositionId, shuffle)
                checkNotNull(record(playlistId)) { "no playlist $playlistId" }
            }
        val start =
            if (startPositionId == null) {
                0
            } else {
                playing.tracks.indices
                    .firstOrNull { positionId(playing, playing.tracks[it]) == startPositionId }
                    .let { checkNotNull(it) { "no entry $startPositionId in playlist $playlistId" } }
            }
        player.play(BridgePlaybackSourceKind.TRACKS, playing.tracks, start, shuffle)
        return BridgePlayOutcome.Playing
    }

    override suspend fun removePlaylistEntry(
        playlist: String,
        position: String,
    ) = change(PlaylistCall.RemoveEntry(playlist, position)) { all ->
        all.map { if (it.id == playlist) it.copy(tracks = it.tracks.filter { track -> positionId(it, track) != position }) else it }
    }

    override suspend fun movePlaylistEntry(
        playlist: String,
        position: String,
        place: BridgeEntryPlace,
    ) = change(PlaylistCall.MoveEntry(playlist, position, place)) { all ->
        all.map { record ->
            if (record.id != playlist) return@map record
            val from = record.tracks.indexOfFirst { positionId(record, it) == position }
            val to =
                when (place) {
                    BridgeEntryPlace.Up -> from - 1
                    BridgeEntryPlace.Down -> from + 1
                    is BridgeEntryPlace.Beside -> unfaked("movePlaylistEntry beside another entry")
                }
            val moved = record.tracks.toMutableList()
            moved.add(to, moved.removeAt(from))
            record.copy(tracks = moved)
        }
    }

    override suspend fun editPlaylist(
        id: String,
        name: String,
        sharing: BridgeSharing,
    ) = change(PlaylistCall.Edit(id, name, sharing)) { all ->
        all.map { if (it.id == id) it.copy(name = name, sharing = sharing) else it }
    }

    override suspend fun deletePlaylist(id: String) = change(PlaylistCall.Delete(id)) { all -> all.filter { it.id != id } }

    override suspend fun appendPlaylistEntry(
        playlist: String,
        track: String,
    ): String {
        val added = checkNotNull(RunLibrary.tracks.firstOrNull { it.trackId == track }) { "no track $track" }
        change(PlaylistCall.AppendEntry(playlist, track)) { all ->
            all.map { if (it.id == playlist) it.copy(tracks = it.tracks + added) else it }
        }
        return positionId(checkNotNull(synchronized(lock) { record(playlist) }) { "no playlist $playlist" }, added)
    }

    override suspend fun createPlaylist(
        name: String,
        sharing: BridgeSharing,
        trackIds: List<String>,
    ): String {
        val id = synchronized(lock) { "created-playlist-${++created}" }
        val tracks =
            trackIds.map { trackId ->
                checkNotNull(RunLibrary.tracks.firstOrNull { it.trackId == trackId }) { "no track $trackId" }
            }
        change(PlaylistCall.Create(name, sharing, trackIds)) { it + PlaylistRecord(id, name, sharing, tracks) }
        return id
    }
}

/** A playlist's head, which answers each id the page points it at and again when the playlist changes. */
internal class FakePlaylistHeadRead(
    val read: FakeDetailRead<String, BridgePlaylistHead>,
) : PlaylistHeadSubscription(PlaylistsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgePlaylistHeadSnapshot = read.next().let { (id, value) -> BridgePlaylistHeadSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

/** A playlist's entries, which answer each id the page points them at and again when the playlist changes. */
internal class FakePlaylistEntriesRead(
    val read: FakeDetailRead<String, List<BridgePlaylistEntryRow>>,
) : PlaylistEntriesSubscription(PlaylistsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgePlaylistEntriesSnapshot = read.next().let { (id, value) -> BridgePlaylistEntriesSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}
