package fm.bae.app.playback

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.albumdetail.AlbumPage
import kotlinx.coroutines.awaitCancellation
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeAccessKeyOutcome
import uniffi.bae_bridge.BridgeCopyReset
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgePagedList
import uniffi.bae_bridge.BridgePictureTiles
import uniffi.bae_bridge.BridgeSaveSyncConfig
import uniffi.bae_bridge.BridgeSetupCancellation
import uniffi.bae_bridge.BridgeStorageSetup
import uniffi.bae_bridge.BridgeSyncRetryOutcome
import uniffi.bae_bridge.BridgeTrackChoice
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.ListCountSubscription
import uniffi.bae_bridge.ListPageSubscription
import uniffi.bae_bridge.ListViewSubscription
import uniffi.bae_bridge.MovingToThisDeviceLineSubscription
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_playback.BridgePlayback
import uniffi.bae_bridge_search.BridgeSearch
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.BridgeTopPlayable
import uniffi.bae_bridge_shared.BridgeAlbumSearchResult
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeTrackList

/** A bridge call a test fake doesn't fake: fail naming it. */
internal fun unfaked(method: String): Nothing = throw AssertionError("the test reached $method, which its fake doesn't fake")

/**
 * The bridge handle the Android tests run against. It implements every call of
 * [AppHandleInterface], so a call the bridge gains is a compile error here, not
 * a test that reaches the native library with no handle. A call no test fakes
 * fails with [unfaked].
 */
internal open class FakeAppHandle(
    val albumList: FakeAlbumList = FakeAlbumList(),
    albumDetails: Map<String, AlbumPage> = emptyMap(),
    private val composerDetailRows: Map<String, List<BridgeComposerDetailRow>> = emptyMap(),
    private val workChildren: Map<String, List<BridgeWorkChild>> = emptyMap(),
    albumTracks: Map<String, List<BridgeListedTrack>> = emptyMap(),
    releaseDetails: Map<String, BridgeRelease> = emptyMap(),
    releaseTracks: Map<String, List<BridgeTrack>> = emptyMap(),
    /** The handle's playback calls, which a test reads or replaces. */
    val playback: FakePlayback = FakePlayback(),
    private val searchResults: (query: String) -> BridgeSearchResults = { BridgeFixtures.searchResults() },
    private val searchTopPlayable: (query: String) -> BridgeTopPlayable? = { null },
    private val initialSearchError: (query: String) -> uniffi.bae_bridge_shared.BridgeException? = { null },
    var deliverSearchResultsImmediately: Boolean = true,
    /** The settings calls, which a test that fakes one passes its own. */
    val settings: FakeSettings = FakeSettings(),
) : PlaylistFakeAppHandle() {
    override fun settings(): FakeSettings = settings

    override fun playback(): BridgePlayback = playback

    private val people = FakePeople(composerDetailRows, workChildren)

    override fun people(): FakePeople = people

    private val albums = FakeAlbums(albumList, albumDetails, albumTracks, releaseDetails, releaseTracks)

    override fun albums(): FakeAlbums = albums

    private val transfers by lazy { FakeTransfers(downloadCounts) }

    override fun transfers(): FakeTransfers = transfers

    val albumChoicesSubscriptions get() = albums.albumChoicesSubscriptions
    val searchSubscriptions = mutableListOf<FakeLibrarySearchSubscription>()

    /** Closing the fake releases nothing. */
    override fun close() {}

    /** The sync status the handle answers, which a test delivers to. */
    val syncStatus = FakeSyncStatusSubscription()

    override fun subscribeSyncStatus() = syncStatus

    val syncIndicator = FakeSyncIndicatorSubscription()
    val uploadingLine = FakeUploadingLineSubscription()

    override fun subscribeSyncIndicator() = syncIndicator

    override fun subscribeSyncing() = FakeSyncingSubscription()

    override fun subscribeUploadingLine() = uploadingLine

    override fun subscribePinningLine() = FakePinningLineSubscription()

    override fun subscribeMovingToThisDeviceLine(): MovingToThisDeviceLineSubscription = unfaked("subscribeMovingToThisDeviceLine")

    /** The download counts the transfers area answers, which a test delivers to. */
    val downloadCounts = FakeDownloadCountsSubscription()

    override fun subscribeUploadsPaused() = FakeUploadsPausedSubscription()

    /** Whether files wait for unmetered networks, as the handle answers it and a test delivers it. */
    val unmeteredOnly = FakeUnmeteredOnlySubscription()

    override fun subscribeUnmeteredOnly() = unmeteredOnly

    override fun feedActivityBars(): FastValueStream = FakeFastValueStream()

    override fun triggerSync() {}

    override suspend fun fetchLibraryImageBytes(
        image: BridgeImageRef,
        pixels: UInt?,
    ): ByteArray? = null

    override fun subscribeListView(
        list: BridgeList,
        first: ULong,
        last: ULong,
    ): ListViewSubscription = unfaked("subscribeListView")

    override fun subscribeListCount(list: BridgeList): ListCountSubscription = unfaked("subscribeListCount")

    override fun subscribeListPage(
        list: BridgePagedList,
        offset: ULong,
        limit: ULong,
    ): ListPageSubscription {
        val read = searchAlbumList((list as BridgePagedList.SearchAlbums).query).openPage(offset, limit)
        return object : ListPageSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()
        }
    }

    override fun subscribeListPageCount(list: BridgePagedList): ListCountSubscription {
        val read = searchAlbumList((list as BridgePagedList.SearchAlbums).query).openCount()
        return object : ListCountSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()
        }
    }

    private val searchAlbumLists = mutableMapOf<String, FakeListPaging<BridgeAlbumSearchResult, BridgeListRows, BridgeListCount>>()

    override fun search(): BridgeSearch =
        FakeSearch(searchResults, searchTopPlayable, initialSearchError, { deliverSearchResultsImmediately }, searchSubscriptions::add)

    fun albumTrackList(albumId: String): FakeList<BridgeListedTrack> = albums.albumTrackList(albumId)

    /**
     * The albums a search for [query] lists as the bridge lists them, which a test changes and delivers: the
     * search's albums, whose count fails with the phrase's search error.
     */
    fun searchAlbumList(query: String): FakeListPaging<BridgeAlbumSearchResult, BridgeListRows, BridgeListCount> =
        searchAlbumLists.getOrPut(query) {
            FakeListPaging(
                searchResults(query).albums,
                { BridgeListRows.SearchAlbums(it) },
                { size -> BridgeListCount(size.toULong(), size.toULong(), BridgeListCountExtra.None) },
                deliverImmediately = deliverSearchResultsImmediately,
                countFailure = initialSearchError(query),
            )
        }

    // Every other call the bridge offers: a test that reaches one fakes it here first.

    override fun closeLibrary(closing: BridgeLibraryClosing?) {
        unfaked("closeLibrary")
    }

    override suspend fun trackIdsBetween(
        list: BridgeTrackList,
        anchorId: String,
        targetId: String,
    ): List<String> = unfaked("trackIdsBetween")

    override suspend fun pickedTracksInOrder(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): List<String> = unfaked("pickedTracksInOrder")

    override suspend fun trackIdsOfChoices(
        choices: List<BridgeTrackChoice>,
        sortCriteria: List<BridgeSortCriterion>,
        groupByArtist: Boolean,
    ): List<String> = unfaked("trackIdsOfChoices")

    override suspend fun saveSyncConfig(
        configData: BridgeSaveSyncConfig,
        setup: BridgeLibrarySetup?,
    ): BridgeStorageSetup = unfaked("saveSyncConfig")

    override suspend fun fetchReleaseImageBytes(
        releaseId: String,
        source: BridgeGallerySource,
        pixels: UInt,
    ): ByteArray = unfaked("fetchReleaseImageBytes")

    override suspend fun pictureTiles(source: BridgeCoverImageSource): BridgePictureTiles = unfaked("pictureTiles")

    override suspend fun pictureTile(
        source: BridgeCoverImageSource,
        level: UInt,
        x: UInt,
        y: UInt,
    ): ByteArray = unfaked("pictureTile")

    override suspend fun removeLibrary(closing: BridgeLibraryClosing?): BridgeLibraryRemoval = unfaked("removeLibrary")

    override suspend fun cancelReleaseTransition(releaseId: String) {
        unfaked("cancelReleaseTransition")
    }

    override suspend fun getUploadsPaused(): Boolean = unfaked("getUploadsPaused")

    override suspend fun reconnectSync() {
        unfaked("reconnectSync")
    }

    override suspend fun releaseMemory() {
        unfaked("releaseMemory")
    }

    override suspend fun retryNow(): BridgeSyncRetryOutcome = unfaked("retryNow")

    override suspend fun useAccessKey(
        accessKeyId: String,
        secretAccessKey: String,
        cancellation: BridgeCancellation,
    ): BridgeAccessKeyOutcome = unfaked("useAccessKey")

    /**
     * A session waits for a copy reset from its start, and this copy is never behind: the wait ends only when the
     * session cancels it.
     */
    override suspend fun copyReset(): BridgeCopyReset = awaitCancellation()

    override suspend fun retryOutbox() {
        unfaked("retryOutbox")
    }

    override fun cancelStorageSetup(): BridgeSetupCancellation = unfaked("cancelStorageSetup")

    override suspend fun dismissUndoneStorageSetup(operation: Long) {
        unfaked("dismissUndoneStorageSetup")
    }

    override suspend fun setUnmeteredOnly(unmeteredOnly: Boolean): Unit = unfaked("setUnmeteredOnly")

    override suspend fun setSyncPaused(paused: Boolean): Unit = unfaked("setSyncPaused")
}
