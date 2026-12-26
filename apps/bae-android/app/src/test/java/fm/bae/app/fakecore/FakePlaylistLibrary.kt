package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge_playback.BridgePlaybackSourceKind
import uniffi.bae_bridge_playlists.BridgeBesideEntry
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
import uniffi.bae_bridge_playlists.PlaylistEntriesSubscription
import uniffi.bae_bridge_playlists.PlaylistHeadSubscription
import uniffi.bae_bridge_playlists.PlaylistsEmptySubscription
import uniffi.bae_bridge_playlists.PlaylistsSubscription
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_playlists.NoHandle as PlaylistsNoHandle

/** The track IDs a test gives a playlist before the library opens. */
internal data class PlaylistFixture(
    val id: String,
    val name: String,
    val sharing: BridgeSharing,
    val trackIds: List<String>,
)

private data class PlaylistEntry(
    val positionId: String,
    val track: BridgeListedTrack,
)

private data class PlaylistRecord(
    val id: String,
    val name: String,
    val sharing: BridgeSharing,
    val entries: List<PlaylistEntry>,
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
 * The playlists of a library, as the bridge's playlists area answers for the person who owns them all: the list,
 * whether it is empty, each playlist's head and entries. A call that changes a playlist changes what the fake holds and delivers
 * each read it reaches, once, when the read's value differs from the one it last delivered, as core's live queries do.
 * A play starts [player].
 */
internal class FakePlaylistLibrary(
    private val line: AnswerLine?,
    initial: List<PlaylistFixture>,
    private val tracksById: Map<String, BridgeListedTrack>,
    private val player: FakePlayer,
) : FakePlaylists(line) {
    private val lock = Any()
    private var lastPosition = 0
    private var created = 0
    private val playlists =
        initial.associateTo(linkedMapOf()) { fixture ->
            fixture.id to PlaylistRecord(fixture.id, fixture.name, fixture.sharing, fixture.trackIds.map { entry(track(it)) })
        }
    private val rowsRead = Delivery<List<BridgePlaylistListRow>>().also { it.publish(rows()) }
    private val emptyRead = Delivery<Boolean>().also { it.publish(playlists.isEmpty()) }

    /** The calls the app made that change or play a playlist, in order. */
    val calls = mutableListOf<PlaylistCall>()

    private val headReads = mutableListOf<FakePlaylistHeadRead>()
    private val entryReads = mutableListOf<FakePlaylistEntriesRead>()

    private fun card(record: PlaylistRecord) =
        BridgeFixtures.playlistCard(record.id, record.name, record.sharing, trackCount = record.entries.size.toULong())

    private fun head(record: PlaylistRecord) =
        BridgeFixtures.playlistHead(
            BridgeFixtures.playlistSummary(record.id, record.name, record.sharing, trackCount = record.entries.size.toULong()),
            empty = record.entries.isEmpty(),
        )

    fun entryRows(id: String): List<BridgePlaylistEntryRow>? =
        synchronized(lock) {
            playlists[id]?.entries?.let { entries ->
                entries.mapIndexed { index, entry ->
                    BridgePlaylistEntryRow(
                        positionId = entry.positionId,
                        trackRow =
                            BridgeTrackRow(
                                track = entry.track,
                                current = player.currentTrack.markOf(entry.track.trackId),
                            ),
                        number = (index + 1).toULong(),
                        canMoveUp = index > 0,
                        canMoveDown = index < entries.lastIndex,
                    )
                }
            }
        }

    private fun rows() = playlists.values.map { BridgePlaylistListRow(playlist = card(it), yours = true) }

    init {
        player.watchCurrentTrack { synchronized(lock) { entryReads.forEach { it.read.reload() } } }
    }

    /** Delete the playlist [id] as another device does, and answer its entries reads; its head reads are still to answer. */
    fun deleteElsewhereAnsweringEntries(id: String) =
        synchronized(lock) {
            playlists.remove(id)
            entryReads.forEach { it.read.reload() }
        }

    /** Deliver each read the change reached. */
    private fun changed() {
        rowsRead.publish(rows())
        emptyRead.publish(playlists.isEmpty())
        headReads.forEach { it.read.reload() }
        entryReads.forEach { it.read.reload() }
    }

    private fun <T> change(
        call: PlaylistCall,
        edit: () -> T,
    ): T =
        synchronized(lock) {
            calls += call
            val result = edit()
            changed()
            result
        }

    private fun requirePlaylist(id: String): PlaylistRecord = playlists[id] ?: missingPlaylistEntry()

    private fun PlaylistRecord.requirePosition(position: String): Int =
        entries.indexOfFirst { it.positionId == position }.takeIf { it >= 0 } ?: missingPlaylistEntry()

    /** Where the entry [moving] goes among the other entries to be [beside] one of them. */
    private fun PlaylistRecord.positionBeside(
        beside: BridgeBesideEntry,
        moving: String,
    ): Int {
        val others = copy(entries = entries.filterNot { it.positionId == moving })
        return when (beside) {
            is BridgeBesideEntry.Before -> others.requirePosition(beside.positionId)
            is BridgeBesideEntry.After -> others.requirePosition(beside.positionId) + 1
        }
    }

    private fun missingPlaylistEntry(): Nothing =
        throw BridgeException.Diagnostic(BridgeErrorCategory.Config, "the playlist or entry no longer exists")

    override fun subscribePlaylists(): PlaylistsSubscription =
        synchronized(lock) { FakePlaylistsSubscription(line).also { rowsRead.add(it::deliver) } }

    override fun subscribePlaylistsEmpty(own: Boolean): PlaylistsEmptySubscription =
        synchronized(lock) { FakePlaylistsEmptySubscription(line).also { emptyRead.add(it::deliver) } }

    override fun subscribeCanCreatePlaylist(): CanCreatePlaylistSubscription =
        FakeCanCreatePlaylistSubscription(line).also { it.deliver(BridgeCanCreatePlaylist(canCreate = true)) }

    override fun subscribePlaylistAddTargets(): PlaylistAddTargetsSubscription =
        FakePlaylistAddTargetsSubscription(line).also { it.deliver(synchronized(lock) { playlists.values.map(::card) }) }

    override fun subscribePlaylistHead(): PlaylistHeadSubscription =
        synchronized(lock) {
            FakePlaylistHeadRead(FakeDetailRead(line) { id -> synchronized(lock) { playlists[id]?.let(::head) } }).also { headReads += it }
        }

    override fun subscribePlaylistEntries(): PlaylistEntriesSubscription =
        synchronized(lock) {
            FakePlaylistEntriesRead(FakeDetailRead(line, ::entryRows)).also {
                entryReads +=
                    it
            }
        }

    override suspend fun playPlaylist(
        playlistId: String,
        startPositionId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        val entries =
            synchronized(lock) {
                calls += PlaylistCall.Play(playlistId, startPositionId, shuffle)
                playlists[playlistId]?.entries.orEmpty()
            }
        val start =
            if (startPositionId == null) {
                if (entries.isEmpty()) return BridgePlayOutcome.NothingToPlay
                0
            } else {
                val index = entries.indexOfFirst { it.positionId == startPositionId }
                if (index < 0) return BridgePlayOutcome.StartMissing
                index
            }
        return player.startPlaying(BridgePlaybackSourceKind.TRACKS, entries.map(PlaylistEntry::track), start, shuffle)
    }

    override suspend fun removePlaylistEntry(
        playlist: String,
        position: String,
    ) = change(PlaylistCall.RemoveEntry(playlist, position)) {
        val record = requirePlaylist(playlist)
        val from = record.requirePosition(position)
        val remaining = record.entries.toMutableList()
        remaining.removeAt(from)
        playlists[playlist] = record.copy(entries = remaining)
    }

    override suspend fun movePlaylistEntry(
        playlist: String,
        position: String,
        place: BridgeEntryPlace,
    ): Unit =
        change(PlaylistCall.MoveEntry(playlist, position, place)) {
            val record = requirePlaylist(playlist)
            val from = record.requirePosition(position)
            val to =
                when (place) {
                    BridgeEntryPlace.Up -> maxOf(0, from - 1)
                    BridgeEntryPlace.Down -> minOf(record.entries.lastIndex, from + 1)
                    is BridgeEntryPlace.Beside -> record.positionBeside(place.place, moving = position)
                }
            if (from != to) {
                val moved = record.entries.toMutableList()
                moved.add(to, moved.removeAt(from))
                playlists[playlist] = record.copy(entries = moved)
            }
        }

    override suspend fun editPlaylist(
        id: String,
        name: String,
        sharing: BridgeSharing,
    ) = change(PlaylistCall.Edit(id, name, sharing)) {
        playlists[id] = requirePlaylist(id).copy(name = name, sharing = sharing)
    }

    override suspend fun deletePlaylist(id: String) {
        change(PlaylistCall.Delete(id)) { playlists.remove(id) ?: missingPlaylistEntry() }
    }

    override suspend fun appendPlaylistEntry(
        playlist: String,
        track: String,
    ): String =
        change(PlaylistCall.AppendEntry(playlist, track)) {
            val current = requirePlaylist(playlist)
            val added = entry(track(track))
            playlists[playlist] = current.copy(entries = current.entries + added)
            added.positionId
        }

    override suspend fun createPlaylist(
        name: String,
        sharing: BridgeSharing,
        trackIds: List<String>,
    ): String =
        change(PlaylistCall.Create(name, sharing, trackIds)) {
            val tracks = trackIds.map(::track)
            val id = "created-playlist-${++created}"
            playlists[id] = PlaylistRecord(id, name, sharing, tracks.map(::entry))
            id
        }

    private fun entry(track: BridgeListedTrack) = PlaylistEntry("position-${++lastPosition}", track)

    private fun track(id: String): BridgeListedTrack = checkNotNull(tracksById[id]) { "no track $id" }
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
