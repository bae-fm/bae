package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.data.TestImages
import fm.bae.app.ui.albumpage.AlbumPage
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgePagedList
import uniffi.bae_bridge.BridgePictureTiles
import uniffi.bae_bridge.BridgeTrackChoice
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.ListCountSubscription
import uniffi.bae_bridge.ListPageSubscription
import uniffi.bae_bridge.ListViewSubscription
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_playback.BridgePlayback
import uniffi.bae_bridge_search.BridgeAlbumSearchResult
import uniffi.bae_bridge_search.BridgeSearch
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.BridgeTopPlayable
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeLibraryImageType
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePictureSlot
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeTrackList
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_shared.ShareStream

internal val personPictureJpeg by lazy { TestImages.jpeg(64) }

/** A bridge call a test fake doesn't fake: fail naming it. */
internal fun unfaked(method: String): Nothing = throw AssertionError("the test reached $method, which its fake doesn't fake")

/** A picture read the app followed: what it read, in which slot, and the stream of its share. */
internal class FakePictureRead(
    val source: BridgeCoverImageSource,
    val slot: BridgePictureSlot,
    val shares: FakeShareStream,
)

/**
 * The bridge handle the Android tests run against. It implements every call of
 * [AppHandleInterface], so a call the bridge gains is a compile error here, not
 * a test that reaches the native library with no handle. A call no test fakes
 * fails with [unfaked].
 */
internal open class FakeAppHandle(
    /** The line that the handle's reads and calls owe their answers to, or none when the test hands them on itself. */
    private val line: AnswerLine? = null,
    val albumList: FakeAlbumList = FakeAlbumList(line = line),
    albumDetails: Map<String, AlbumPage> = emptyMap(),
    private val composerDetailRows: Map<String, List<BridgeComposerDetailRow>> = emptyMap(),
    private val workChildren: Map<String, List<BridgeWorkChild>> = emptyMap(),
    albumTracks: Map<String, List<BridgeListedTrack>> = emptyMap(),
    releaseDetails: Map<String, BridgeRelease> = emptyMap(),
    releaseTracks: Map<String, List<BridgeTrack>> = emptyMap(),
    /** The handle's playback calls, which a test reads or replaces. */
    val playback: FakePlayback = FakePlayback(line),
    private val searchResults: (query: String) -> BridgeSearchResults = { BridgeFixtures.searchResults() },
    private val searchTopPlayable: (query: String) -> BridgeTopPlayable? = { null },
    private val initialSearchError: (query: String) -> uniffi.bae_bridge_shared.BridgeException? = { null },
    var deliverSearchResultsImmediately: Boolean = true,
    /** The settings calls, which a test that fakes one passes its own. */
    val settings: FakeSettings = FakeSettings(line),
    /** The lists the albums area answers, by request; see [FakeAlbums]. */
    albumLists: (BridgeAlbumsList) -> FakeList<*>? = { null },
    albumSections: (List<BridgeSortCriterion>) -> List<BridgeLibraryBrowseSection> = { emptyList() },
    /** What the people area answers a person's page, a work's page and a work's releases with, by id. */
    workHeads: Map<String, BridgeWorkSummary> = emptyMap(),
    workReleases: Map<String, List<BridgeWorkReleaseSummary>> = emptyMap(),
    workTracks: Map<String, List<BridgeListedTrack>> = emptyMap(),
    workSections: Map<String, BridgeWorkSections> = emptyMap(),
    workParts: Map<String, List<BridgeWorkSummary>> = emptyMap(),
    /** The albums whose pages a test changes, by album id: each answers its page from its model. */
    albumModels: Map<String, AlbumPageModel> = emptyMap(),
    /** The playlists calls, which a test that fakes the playlists passes its own. */
    playlists: FakePlaylists = FakePlaylists(line),
    /** The plays History lists, or null when no test fakes History. */
    private val history: FakeHistory? = null,
) : PlaylistFakeAppHandle(playlists) {
    override fun settings(): FakeSettings = settings

    override fun playback(): BridgePlayback = playback

    private val syncCalls = FakeSync(line)

    /** The download counts the transfers area answers, which a test delivers to. */
    val downloadCounts = FakeDownloadCountsSubscription(line)

    /** Which releases the library offers to pin, and the pin calls the app makes, as the handle's reads answer them. */
    val pinning = FakePinning(line, downloadCounts, syncCalls.syncIndicator, syncCalls.pinningLine)

    private val people =
        FakePeople(line, composerDetailRows, workChildren, workHeads, workReleases, workTracks, workSections, workParts)

    override fun people(): FakePeople = people

    private val albums =
        FakeAlbums(
            line,
            albumList,
            albumDetails,
            albumTracks,
            releaseDetails,
            releaseTracks,
            pinning,
            albumLists,
            albumSections,
            albumModels,
        )

    override fun albums(): FakeAlbums = albums

    init {
        settings.albums = albums
        playback.watchCurrentTrack(albums::markCurrentTrack)
        playback.watchCurrentTrack(people::markCurrentTrack)
        playback.tracksInRelease = { releaseId -> albumModels.values.first { model -> model.hasRelease(releaseId) }.trackCount(releaseId) }
    }

    private val transfers by lazy { FakeTransfers(downloadCounts, pinning) }

    override fun transfers(): FakeTransfers = transfers

    val albumChoicesSubscriptions get() = albums.albumChoicesSubscriptions
    val searchSubscriptions = mutableListOf<FakeLibrarySearchSubscription>()

    /** Closing the fake releases nothing. */
    override fun close() {}

    override fun sync(): FakeSync = syncCalls

    /** The sync status the handle answers, which a test delivers to. */
    val syncStatus: FakeSyncStatusSubscription get() = syncCalls.syncStatus

    /** How many times the app asked the sync to retry now. */
    val retriedNow: Int get() = syncCalls.retriedNow

    val syncIndicator: FakeSyncIndicatorSubscription get() = syncCalls.syncIndicator

    val uploadingLine: FakeUploadingLineSubscription get() = syncCalls.uploadingLine

    val metadataLine: FakeDownloadingMetadataLineSubscription get() = syncCalls.metadataLine

    /** Whether files wait for unmetered networks, as the handle answers it and a test delivers it. */
    val unmeteredOnly: FakeUnmeteredOnlySubscription get() = syncCalls.unmeteredOnly

    override fun feedActivityBars(): FastValueStream = FakeFastValueStream()

    data class LibraryImageCall(
        val image: BridgeImageRef,
        val slot: BridgePictureSlot?,
    )

    private val imageCalls = mutableListOf<LibraryImageCall>()
    val libraryImageCalls: List<LibraryImageCall> get() = synchronized(imageCalls) { imageCalls.toList() }

    override suspend fun fetchLibraryImageBytes(
        image: BridgeImageRef,
        slot: BridgePictureSlot?,
    ): ByteArray? {
        synchronized(imageCalls) { imageCalls += LibraryImageCall(image, slot) }
        return when (image.imageType) {
            BridgeLibraryImageType.PERSON_PICTURE, BridgeLibraryImageType.ARTIST -> personPictureJpeg
            BridgeLibraryImageType.COVER -> null
        }
    }

    override fun subscribeListView(
        list: BridgeList,
        rows: BridgeRowsOnScreen,
    ): ListViewSubscription =
        when (list) {
            is BridgeList.History -> (history ?: unfaked("subscribeListView of History")).openView(list.member)
            else -> unfaked("subscribeListView of $list")
        }

    override fun subscribeListCount(list: BridgeList): ListCountSubscription =
        when (list) {
            is BridgeList.History -> (history ?: unfaked("subscribeListCount of History")).openCount(list.member)
            else -> unfaked("subscribeListCount of $list")
        }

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
        FakeSearch(
            line,
            searchResults,
            searchTopPlayable,
            initialSearchError,
            { deliverSearchResultsImmediately },
            searchSubscriptions::add,
        )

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
                line = line,
            )
        }

    // Every other call the bridge offers: a test that reaches one fakes it here first.

    /** Closing the fake closes no library, and writes no step. */
    override fun closeLibrary(closing: BridgeLibraryClosing?) {}

    override suspend fun trackIdsBetween(
        list: BridgeTrackList,
        anchorId: String,
        targetId: String,
    ): List<String> = unfaked("trackIdsBetween")

    override suspend fun trackIdsOfChoices(
        choices: List<BridgeTrackChoice>,
        sortCriteria: List<BridgeSortCriterion>,
        groupByArtist: Boolean,
    ): List<String> = unfaked("trackIdsOfChoices")

    override suspend fun fetchReleaseImageBytes(
        releaseId: String,
        source: BridgeGallerySource,
        slot: BridgePictureSlot,
    ): ByteArray = ReleaseGalleryPictures.bytes(pictureNamed(source))

    override fun feedPictureReadShare(
        source: BridgeCoverImageSource,
        slot: BridgePictureSlot,
    ): ShareStream {
        val stream = FakeShareStream()
        pictureReads += FakePictureRead(source, slot, stream)
        return stream
    }

    /** Each picture read whose share the app has followed, oldest first, with the stream that tells it. */
    val pictureReads = mutableListOf<FakePictureRead>()

    override suspend fun pictureTiles(source: BridgeCoverImageSource): BridgePictureTiles =
        ReleaseGalleryPictures.tiles(pictureNamed((source as BridgeCoverImageSource.ReleaseImage).source))

    override suspend fun pictureTile(
        source: BridgeCoverImageSource,
        level: UInt,
        x: UInt,
        y: UInt,
    ): ByteArray = ReleaseGalleryPictures.bytes(pictureNamed((source as BridgeCoverImageSource.ReleaseImage).source))

    /** The file name of the picture a gallery source names, which a fake release's gallery lists by file name. */
    private fun pictureNamed(source: BridgeGallerySource): String =
        (source as? BridgeGallerySource.ReleaseFile)?.fileId ?: unfaked("a picture that is no image file of a release: $source")

    override suspend fun removeLibrary(closing: BridgeLibraryClosing?): BridgeLibraryRemoval = unfaked("removeLibrary")

    override suspend fun releaseMemory() {
        unfaked("releaseMemory")
    }
}
