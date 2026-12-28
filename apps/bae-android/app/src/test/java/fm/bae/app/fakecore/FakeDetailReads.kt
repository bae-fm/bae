package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import uniffi.bae_bridge_albums.AlbumHeadSubscription
import uniffi.bae_bridge_albums.AlbumReleaseChoicesSubscription
import uniffi.bae_bridge_albums.AlbumReleaseSubscription
import uniffi.bae_bridge_albums.AlbumTrackListSubscription
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumHeadSnapshot
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoicesSnapshot
import uniffi.bae_bridge_albums.BridgeAlbumReleaseSnapshot
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeAlbumTrackListSnapshot
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLackedAlbumSnapshot
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseDetailsSnapshot
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeReleaseStorageBandSnapshot
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeTrackCreditsSnapshot
import uniffi.bae_bridge_albums.LackedAlbumSubscription
import uniffi.bae_bridge_albums.ReleaseDetailsSubscription
import uniffi.bae_bridge_albums.ReleaseStorageBandSubscription
import uniffi.bae_bridge_albums.TrackCreditsSubscription
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeLackedWorkSnapshot
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonEditTextSnapshot
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonHeadSnapshot
import uniffi.bae_bridge_people.BridgeWorkHeadSnapshot
import uniffi.bae_bridge_people.BridgeWorkPartsSnapshot
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkReleasesSnapshot
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_people.BridgeWorkSectionsSnapshot
import uniffi.bae_bridge_people.BridgeWorkTracksSnapshot
import uniffi.bae_bridge_people.LackedWorkSubscription
import uniffi.bae_bridge_people.PersonEditTextSubscription
import uniffi.bae_bridge_people.PersonHeadSubscription
import uniffi.bae_bridge_people.WorkHeadSubscription
import uniffi.bae_bridge_people.WorkPartsSubscription
import uniffi.bae_bridge_people.WorkReleasesSubscription
import uniffi.bae_bridge_people.WorkSectionsSubscription
import uniffi.bae_bridge_people.WorkTracksSubscription
import uniffi.bae_bridge_search.BridgeLibrarySearchSnapshot
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.LibrarySearchSubscription
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_albums.NoHandle as AlbumsNoHandle
import uniffi.bae_bridge_people.NoHandle as PeopleNoHandle
import uniffi.bae_bridge_search.NoHandle as SearchNoHandle

/**
 * A detail read that answers each id it is pointed at with what [lookup] finds for it, recording
 * every id and whether it was cancelled.
 */
internal class FakeDetailRead<Id, Value>(
    line: AnswerLine? = null,
    private val lookup: (Id) -> Value?,
) : HoldsPulls {
    private val events = PullChannel<Pair<Id?, Value?>>(line)
    val requestedIds = mutableListOf<Id>()
    var cancelled = false
    private val owed = OweOnChange<Pair<Id?, Value?>> { events.deliver(it) }

    fun setId(id: Id) {
        requestedIds += id
        owed.oweAlways(id to lookup(id))
    }

    /** Owe the answer for the id the read is pointed at as the lookup gives it now, unless it is the one last owed. */
    fun reload() {
        val id = requestedIds.lastOrNull() ?: return
        owed.owe(id to lookup(id))
    }

    /** Answer the next pull with [error], as a read that failed does. */
    fun fail(error: BridgeException) {
        events.fail(error)
    }

    suspend fun next(): Pair<Id?, Value?> = events.next()

    fun cancel() {
        cancelled = true
        events.cancel()
    }
}

internal class FakeAlbumHeadSubscription(
    val read: FakeDetailRead<String, BridgeAlbumHead>,
) : AlbumHeadSubscription(AlbumsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeAlbumHeadSnapshot = read.next().let { (id, value) -> BridgeAlbumHeadSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeAlbumReleaseChoicesSubscription(
    val read: FakeDetailRead<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>,
) : AlbumReleaseChoicesSubscription(AlbumsNoHandle) {
    override fun setId(id: BridgeAlbumDetailRequest) = read.setId(id)

    override suspend fun next(): BridgeAlbumReleaseChoicesSnapshot =
        read.next().let { (id, value) -> BridgeAlbumReleaseChoicesSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeAlbumReleaseSubscription(
    val read: FakeDetailRead<BridgeAlbumDetailRequest, BridgeRelease>,
) : AlbumReleaseSubscription(AlbumsNoHandle) {
    override fun setId(id: BridgeAlbumDetailRequest) = read.setId(id)

    override suspend fun next(): BridgeAlbumReleaseSnapshot = read.next().let { (id, value) -> BridgeAlbumReleaseSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeAlbumTrackListSubscription(
    val read: FakeDetailRead<BridgeAlbumDetailRequest, BridgeAlbumTrackList>,
) : AlbumTrackListSubscription(AlbumsNoHandle) {
    override fun setId(id: BridgeAlbumDetailRequest) = read.setId(id)

    override suspend fun next(): BridgeAlbumTrackListSnapshot = read.next().let { (id, value) -> BridgeAlbumTrackListSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakePersonHeadSubscription(
    val read: FakeDetailRead<String, BridgePersonHead>,
    private val record: (String) -> Unit,
) : PersonHeadSubscription(PeopleNoHandle) {
    override fun setId(id: String) {
        record(id)
        read.setId(id)
    }

    override suspend fun next(): BridgePersonHeadSnapshot = read.next().let { (id, value) -> BridgePersonHeadSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakePersonEditTextSubscription(
    val read: FakeDetailRead<BridgePersonEditTextRequest, BridgePersonEditText>,
) : PersonEditTextSubscription(PeopleNoHandle) {
    override fun setId(id: BridgePersonEditTextRequest) = read.setId(id)

    override suspend fun next(): BridgePersonEditTextSnapshot = read.next().let { (id, value) -> BridgePersonEditTextSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeReleaseDetailsSubscription(
    val read: FakeDetailRead<String, BridgeReleaseDetails>,
) : ReleaseDetailsSubscription(AlbumsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeReleaseDetailsSnapshot = read.next().let { (id, value) -> BridgeReleaseDetailsSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeReleaseStorageBandSubscription(
    val read: FakeDetailRead<String, BridgeReleaseStorageBand>,
) : ReleaseStorageBandSubscription(AlbumsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeReleaseStorageBandSnapshot =
        read.next().let { (id, value) -> BridgeReleaseStorageBandSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeTrackCreditsSubscription(
    val read: FakeDetailRead<String, BridgeTrackCredits>,
) : TrackCreditsSubscription(AlbumsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeTrackCreditsSnapshot = read.next().let { (id, value) -> BridgeTrackCreditsSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeWorkHeadSubscription(
    val read: FakeDetailRead<String, BridgeWorkSummary>,
    private val record: (String) -> Unit,
) : WorkHeadSubscription(PeopleNoHandle) {
    override fun setId(id: String) {
        record(id)
        read.setId(id)
    }

    override suspend fun next(): BridgeWorkHeadSnapshot = read.next().let { (id, value) -> BridgeWorkHeadSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeWorkPartsSubscription(
    val read: FakeDetailRead<String, List<BridgeWorkSummary>>,
) : WorkPartsSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeWorkPartsSnapshot = read.next().let { (id, value) -> BridgeWorkPartsSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeWorkReleasesSubscription(
    val read: FakeDetailRead<String, List<BridgeWorkReleaseSummary>>,
) : WorkReleasesSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeWorkReleasesSnapshot = read.next().let { (id, value) -> BridgeWorkReleasesSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeWorkTracksSubscription(
    val read: FakeDetailRead<String, List<BridgeTrackRow>>,
) : WorkTracksSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeWorkTracksSnapshot = read.next().let { (id, value) -> BridgeWorkTracksSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeWorkSectionsSubscription(
    val read: FakeDetailRead<String, BridgeWorkSections>,
) : WorkSectionsSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeWorkSectionsSnapshot = read.next().let { (id, value) -> BridgeWorkSectionsSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

/**
 * A live search that answers each query it is pointed at with whatever [answer] gives for it, and
 * any value a test emits for the query it holds now.
 */
internal class FakeLibrarySearchSubscription(
    line: AnswerLine?,
    private val answer: (String) -> Result<BridgeSearchResults>?,
) : LibrarySearchSubscription(SearchNoHandle) {
    private val events = PullChannel<BridgeLibrarySearchSnapshot>(line)
    private var query: String? = null
    private var revision = 0uL

    /** Each query the app set, in order, with the nothing that clears it as null. */
    val queries = mutableListOf<String?>()
    var cancelled = false
        private set
    var closed = false
        private set

    init {
        events.deliver(BridgeLibrarySearchSnapshot(null, BridgeFixtures.searchResults(), revision))
    }

    override fun setQuery(query: String?): ULong {
        if (cancelled) throw BridgeException.Cancelled()
        queries += query
        this.query = query?.trim()?.takeIf { it.isNotEmpty() }
        revision++
        this.query?.let { answer(it)?.let(::emit) }
        return revision
    }

    override suspend fun next(): BridgeLibrarySearchSnapshot = events.next()

    override suspend fun cancel() {
        cancelled = true
        events.cancel()
    }

    override fun close() {
        cancelled = true
        closed = true
    }

    private fun emit(value: Result<BridgeSearchResults>) {
        value.fold(
            onSuccess = { events.deliver(BridgeLibrarySearchSnapshot(query, it, revision)) },
            onFailure = { events.fail(it as BridgeException) },
        )
    }
}

internal class FakeLackedAlbumSubscription(
    val read: FakeDetailRead<String, BridgeLackedAlbum>,
) : LackedAlbumSubscription(AlbumsNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeLackedAlbumSnapshot = read.next().let { (id, value) -> BridgeLackedAlbumSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}

internal class FakeLackedWorkSubscription(
    val read: FakeDetailRead<String, BridgeLackedWork>,
) : LackedWorkSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

    override suspend fun next(): BridgeLackedWorkSnapshot = read.next().let { (id, value) -> BridgeLackedWorkSnapshot(id, value) }

    override suspend fun cancel() = read.cancel()

    override fun close() = read.cancel()
}
