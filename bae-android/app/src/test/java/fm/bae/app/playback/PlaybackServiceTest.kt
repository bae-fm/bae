package fm.bae.app.playback

import android.os.Looper
import androidx.media3.common.Player
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.BugReports
import fm.bae.app.NoErrorDisplays
import fm.bae.app.data.CastStore
import fm.bae.app.data.ConfigStore
import fm.bae.app.data.DownloadStore
import fm.bae.app.data.OpenLibraryStores
import fm.bae.app.data.SessionMessages
import fm.bae.app.data.SyncActivityStore
import fm.bae.app.data.SyncStatusStore
import fm.bae.app.plainCreditText
import fm.bae.app.session.OpenLibrary
import fm.bae.app.session.PlaybackService
import fm.bae.app.testStartSubscriptions
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.channels.Channel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.Robolectric
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.android.controller.ServiceController
import org.robolectric.annotation.Config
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
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseDetailsSnapshot
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeReleaseStorageBandSnapshot
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.BridgeTrackCreditsSnapshot
import uniffi.bae_bridge_albums.ReleaseDetailsSubscription
import uniffi.bae_bridge_albums.ReleaseStorageBandSubscription
import uniffi.bae_bridge_albums.TrackCreditsSubscription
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
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_albums.NoHandle as AlbumsNoHandle
import uniffi.bae_bridge_people.NoHandle as PeopleNoHandle
import uniffi.bae_bridge_search.NoHandle as SearchNoHandle

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class PlaybackServiceTest {
    @Test
    fun onCreateAddsMediaSessionForPlaybackPlayer() {
        val context = RuntimeEnvironment.getApplication()
        val looper = Looper.getMainLooper()
        val session = openLibrary(context, looper)

        val controller = playbackService(session).create()
        val service = controller.get()

        assertEquals(1, service.sessions.size)
        assertEquals(session.playback, service.sessions.single().player)

        controller.destroy()
    }

    @Test
    fun serviceTheSystemCreatesWithNoLibraryOpenStopsItself() {
        val service = Robolectric.buildService(PlaybackService::class.java).create().get()

        assertEquals(0, service.sessions.size)
        assertTrue(shadowOf(service).isStoppedBySelf)
    }

    @Test
    fun destroyingTheServiceDoesNotReleaseThePlayer() {
        val context = RuntimeEnvironment.getApplication()
        val looper = Looper.getMainLooper()
        val session = openLibrary(context, looper)

        playbackService(session).create().destroy()

        // The player is owned by OpenLibrary and must outlive the service: the
        // service can stop and restart (a fresh session over the same player) or
        // be killed by the system. Had onDestroy released the player, projecting a
        // new event would throw "Player is released".
        session.playback.applyPlaybackState(
            playingState(
                trackId = "t1",
                durationMs = 200_000uL,
            ),
        )
        shadowOf(looper).idle()
        assertEquals(Player.STATE_READY, session.playback.playbackState)
    }

    @Test
    fun wireUpDoesNotStartTheServiceBeforePlayback() {
        val context = RuntimeEnvironment.getApplication()
        val handle = FakeAppHandle()
        val session = openLibrary(context, Looper.getMainLooper(), handle)

        session.wireUp(CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate), testStartSubscriptions(handle))

        // The service is started when playback begins on screen, not at library
        // open — a non-foreground service started here is reclaimed before the
        // first track plays.
        assertNull(shadowOf(context).nextStartedService)
    }

    private fun openLibrary(
        context: android.content.Context,
        looper: Looper,
        handle: FakeAppHandle = FakeAppHandle(),
    ): OpenLibrary {
        val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate)
        return OpenLibrary(
            libraryId = "lib-1",
            appHandle = handle,
            diagnostics = FakeDiagnostics(),
            stores =
                OpenLibraryStores(
                    config = ConfigStore(BridgeFixtures.config(), BridgeFixtures.recordedStorage()),
                    syncStatus = SyncStatusStore(),
                    syncActivity = SyncActivityStore(),
                    downloads = DownloadStore(BridgeFixtures.downloadCounts(), initialUnmeteredOnly = false),
                    cast = CastStore(),
                ),
            runtime =
                fm.bae.app.session.OpenLibraryRuntime(
                    playback =
                        BaeCorePlayer(
                            applicationLooper = looper,
                            appHandle = handle,
                            system = PlaybackSystem(context, AudioFocus(context), PlaybackService::class.java, { false }),
                            scope = scope,
                            creditLineText = ::plainCreditText,
                        ),
                    scope = scope,
                    messages = SessionMessages(scope, NoErrorDisplays),
                    bugs = BugReports(),
                    errors = NoErrorDisplays,
                ),
            appContext = context,
        )
    }

    /** The service over [session], driven through the lifecycle the system gives it. */
    private fun playbackService(session: OpenLibrary): ServiceController<PlaybackService> =
        ServiceController.of(PlaybackService { session }, null)
}

/**
 * A detail read that answers each id it is pointed at with what [lookup] finds for it, recording
 * every id and whether it was cancelled.
 */
internal class FakeDetailRead<Id, Value>(
    private val lookup: (Id) -> Value?,
) {
    private val events = Channel<Result<Pair<Id?, Value?>>>(Channel.UNLIMITED)
    val requestedIds = mutableListOf<Id>()
    var cancelled = false

    fun setId(id: Id) {
        requestedIds += id
        events.trySend(Result.success(id to lookup(id)))
    }

    /** Answer the next pull with [error], as a read that failed does. */
    fun fail(error: BridgeException) {
        events.trySend(Result.failure(error))
    }

    suspend fun next(): Pair<Id?, Value?> = events.receive().getOrThrow()

    fun cancel() {
        cancelled = true
        events.close(BridgeException.Cancelled())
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
) : PersonHeadSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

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
) : WorkHeadSubscription(PeopleNoHandle) {
    override fun setId(id: String) = read.setId(id)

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
    val read: FakeDetailRead<String, List<BridgeListedTrack>>,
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
    private val answer: (String) -> Result<BridgeSearchResults>?,
) : LibrarySearchSubscription(SearchNoHandle) {
    private val events = Channel<Result<BridgeLibrarySearchSnapshot>>(Channel.UNLIMITED)
    private var query: String? = null
    private var revision = 0uL
    var cancelled = false
        private set
    var closed = false
        private set

    init {
        events.trySend(Result.success(BridgeLibrarySearchSnapshot(null, BridgeFixtures.searchResults(), revision)))
    }

    override fun setQuery(query: String?): ULong {
        if (cancelled) throw BridgeException.Cancelled()
        this.query = query?.trim()?.takeIf { it.isNotEmpty() }
        revision++
        this.query?.let { answer(it)?.let(::emit) }
        return revision
    }

    override suspend fun next(): BridgeLibrarySearchSnapshot = events.receive().getOrThrow()

    override suspend fun cancel() {
        cancelled = true
        events.trySend(Result.failure(BridgeException.Cancelled()))
    }

    override fun close() {
        cancelled = true
        closed = true
    }

    private fun emit(value: Result<BridgeSearchResults>) {
        events.trySend(value.map { BridgeLibrarySearchSnapshot(query, it, revision) })
    }
}

private fun queryFailure(): BridgeException = BridgeException.Diagnostic(BridgeErrorCategory.Internal, "temporary")
