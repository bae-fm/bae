package fm.bae.app.playback

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.albumdetail.AlbumPage
import kotlinx.coroutines.awaitCancellation
import uniffi.bae_bridge.AirPlayCodePromptCallback
import uniffi.bae_bridge.AppHandleInterface
import uniffi.bae_bridge.BridgeAccessKeyOutcome
import uniffi.bae_bridge.BridgeBrowsingFor
import uniffi.bae_bridge.BridgeCopyReset
import uniffi.bae_bridge.BridgeLibraryClosing
import uniffi.bae_bridge.BridgeLibraryRemoval
import uniffi.bae_bridge.BridgeLibrarySetup
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgeLocalTimeZone
import uniffi.bae_bridge.BridgeMoveToThisDeviceFeeds
import uniffi.bae_bridge.BridgeOutboxFeeds
import uniffi.bae_bridge.BridgePagedList
import uniffi.bae_bridge.BridgePictureTiles
import uniffi.bae_bridge.BridgeQueueLane
import uniffi.bae_bridge.BridgeRepeatMode
import uniffi.bae_bridge.BridgeSaveSyncConfig
import uniffi.bae_bridge.BridgeSetupCancellation
import uniffi.bae_bridge.BridgeStorageFilter
import uniffi.bae_bridge.BridgeStorageSetup
import uniffi.bae_bridge.BridgeStorageSort
import uniffi.bae_bridge.BridgeSyncRetryOutcome
import uniffi.bae_bridge.BridgeTrackChoice
import uniffi.bae_bridge.BridgeUploadReleasesOutcome
import uniffi.bae_bridge.CastPickerListsNothingSubscription
import uniffi.bae_bridge.DownloadCountsSubscription
import uniffi.bae_bridge.FastValueStream
import uniffi.bae_bridge.ListCountSubscription
import uniffi.bae_bridge.ListPageSubscription
import uniffi.bae_bridge.ListViewSubscription
import uniffi.bae_bridge.MovingToThisDeviceLineSubscription
import uniffi.bae_bridge.NoHandle
import uniffi.bae_bridge.PlaybackTimelineSubscription
import uniffi.bae_bridge.PlaybackValuesSubscription
import uniffi.bae_bridge.StorageDownloadQueueSubscription
import uniffi.bae_bridge.StorageOutputQueueSubscription
import uniffi.bae_bridge.StorageSelectionSubscription
import uniffi.bae_bridge.StorageUploadQueueSubscription
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_search.BridgeSearch
import uniffi.bae_bridge_search.BridgeSearchResults
import uniffi.bae_bridge_search.BridgeTopPlayable
import uniffi.bae_bridge_shared.BridgeAlbumSearchResult
import uniffi.bae_bridge_shared.BridgeCancellation
import uniffi.bae_bridge_shared.BridgeCastTranscodeFormat
import uniffi.bae_bridge_shared.BridgeCoverImageSource
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeGallerySource
import uniffi.bae_bridge_shared.BridgeImageRef
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgePlayOutcome
import uniffi.bae_bridge_shared.BridgePreviewTarget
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
    private val searchResults: (query: String) -> BridgeSearchResults = { BridgeFixtures.searchResults() },
    private val searchTopPlayable: (query: String) -> BridgeTopPlayable? = { null },
    private val initialSearchError: (query: String) -> uniffi.bae_bridge_shared.BridgeException? = { null },
    var deliverSearchResultsImmediately: Boolean = true,
    /** The settings calls, which a test that fakes one passes its own. */
    val settings: FakeSettings = FakeSettings(),
) : PlaylistFakeAppHandle() {
    override fun settings(): FakeSettings = settings

    private val people = FakePeople(composerDetailRows, workChildren)

    override fun people(): FakePeople = people

    private val albums = FakeAlbums(albumList, albumDetails, albumTracks, releaseDetails, releaseTracks)

    override fun albums(): FakeAlbums = albums

    var pauseCount = 0
    var resumeCount = 0
    var playbackFailureDismissals = 0

    val playReleaseCalls = mutableListOf<Triple<String, String?, Boolean>>()
    val playTracksCalls = mutableListOf<Pair<List<String>, UInt>>()
    val albumChoicesSubscriptions get() = albums.albumChoicesSubscriptions
    val searchSubscriptions = mutableListOf<FakeLibrarySearchSubscription>()

    /** Closing the fake releases nothing. */
    override fun close() {}

    override fun pause() {
        pauseCount++
    }

    override fun resume() {
        resumeCount++
    }

    override suspend fun savePlaybackState() {}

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

    /** The download counts the handle answers, which a test delivers to. */
    val downloadCounts = FakeDownloadCountsSubscription()

    override fun subscribeDownloadCounts(): DownloadCountsSubscription = downloadCounts

    override fun feedDownloadTransfers(): FastValueStream = FakeFastValueStream()

    override fun feedMoveToThisDeviceTransfers(): BridgeMoveToThisDeviceFeeds =
        BridgeMoveToThisDeviceFeeds.Streams(FakeFastValueStream(), FakeFastValueStream())

    override fun subscribeUploadsPaused() = FakeUploadsPausedSubscription()

    /** Whether files wait for unmetered networks, as the handle answers it and a test delivers it. */
    val unmeteredOnly = FakeUnmeteredOnlySubscription()

    override fun subscribeUnmeteredOnly() = unmeteredOnly

    override fun feedOutboxTransfers(): BridgeOutboxFeeds = BridgeOutboxFeeds.Streams(FakeFastValueStream(), FakeFastValueStream())

    override fun feedUploadFileShares(): FastValueStream = FakeFastValueStream()

    override fun feedPinFileShares(): FastValueStream = FakeFastValueStream()

    override fun feedActivityBars(): FastValueStream = FakeFastValueStream()

    override fun subscribeCastPickerListsNothing(): CastPickerListsNothingSubscription = FakeCastPickerListsNothingSubscription()

    override fun subscribeCastReceivers() = FakeCastReceiversSubscription()

    override fun subscribeQueueStatus() = FakeQueueStatusSubscription()

    override fun subscribeMediaControl() = FakeMediaControlSubscription()

    override fun subscribePreview() = FakePreviewSubscription()

    override fun subscribeUpNext() = FakeUpNextSubscription()

    override fun subscribeSessionUpNext(limit: UInt) = FakeSessionUpNextSubscription()

    /** The playback values the handle answers, which a test delivers to. */
    val playbackValues = FakePlaybackValuesSubscription()

    override fun subscribePlaybackValues(): PlaybackValuesSubscription = playbackValues

    /** The playback timeline the handle answers, which a test delivers to. */
    val playbackTimeline = FakePlaybackTimelineSubscription()

    override fun subscribePlaybackTimeline(): PlaybackTimelineSubscription = playbackTimeline

    override fun feedTrackBuffered(): FastValueStream = FakeFastValueStream()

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

    override fun subscribeStorageSelection(
        filter: BridgeStorageFilter,
        search: String,
    ): StorageSelectionSubscription = unfaked("subscribeStorageSelection")

    override suspend fun storageIdsBetween(
        sort: BridgeStorageSort,
        filter: BridgeStorageFilter,
        search: String,
        from: String,
        to: String,
    ): List<String> = unfaked("storageIdsBetween")

    override suspend fun storageIds(
        filter: BridgeStorageFilter,
        search: String,
    ): List<String> = unfaked("storageIds")

    override fun subscribeStorageUploadQueue(): StorageUploadQueueSubscription = unfaked("subscribeStorageUploadQueue")

    override fun subscribeStorageDownloadQueue(): StorageDownloadQueueSubscription = unfaked("subscribeStorageDownloadQueue")

    override fun subscribeStorageOutputQueue(): StorageOutputQueueSubscription = unfaked("subscribeStorageOutputQueue")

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

    override suspend fun playRelease(
        releaseId: String,
        startTrackId: String?,
        shuffle: Boolean,
    ): BridgePlayOutcome {
        playReleaseCalls.add(Triple(releaseId, startTrackId, shuffle))
        return BridgePlayOutcome.Playing
    }

    override suspend fun playTracks(
        trackIds: List<String>,
        startIndex: UInt,
    ): BridgePlayOutcome {
        playTracksCalls.add(trackIds to startIndex)
        return BridgePlayOutcome.Playing
    }

    // Every other call the bridge offers: a test that reaches one fakes it here first.

    override fun closeLibrary(closing: BridgeLibraryClosing?) {
        unfaked("closeLibrary")
    }

    override suspend fun addNext(trackIds: List<String>): UInt {
        unfaked("addNext")
    }

    override suspend fun addPickedNext(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): UInt {
        unfaked("addPickedNext")
    }

    override suspend fun addPickedToQueue(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): UInt {
        unfaked("addPickedToQueue")
    }

    override suspend fun addReleaseNext(releaseId: String): UInt {
        unfaked("addReleaseNext")
    }

    override suspend fun addReleaseToQueue(releaseId: String): UInt {
        unfaked("addReleaseToQueue")
    }

    override suspend fun addToQueue(trackIds: List<String>): UInt {
        unfaked("addToQueue")
    }

    override suspend fun cancelDownload(releaseId: String) {
        unfaked("cancelDownload")
    }

    override fun cancelSidePauseCountdown() {
        unfaked("cancelSidePauseCountdown")
    }

    override suspend fun dismissPlaybackFailure() {
        playbackFailureDismissals++
    }

    override suspend fun clearPlayingFrom() {
        unfaked("clearPlayingFrom")
    }

    override suspend fun clearUpNext() {
        unfaked("clearUpNext")
    }

    override suspend fun insertInQueue(
        trackIds: List<String>,
        index: UInt,
    ): UInt {
        unfaked("insertInQueue")
    }

    override fun nextTrack() {
        unfaked("nextTrack")
    }

    override suspend fun playLibraryShuffled(): BridgePlayOutcome = unfaked("playLibraryShuffled")

    override suspend fun playReleases(releaseIds: List<String>): BridgePlayOutcome = unfaked("playReleases")

    override fun previewPlay(target: BridgePreviewTarget) {
        unfaked("previewPlay")
    }

    override fun previewSeekByRatio(ratio: Double) {
        unfaked("previewSeekByRatio")
    }

    override fun previewSetPaused(paused: Boolean) {
        unfaked("previewSetPaused")
    }

    override fun previewStop() {
        unfaked("previewStop")
    }

    override fun previewTogglePause() {
        unfaked("previewTogglePause")
    }

    override fun previousTrack() {
        unfaked("previousTrack")
    }

    override suspend fun queuePinReleases(releaseIds: List<String>) {
        unfaked("queuePinReleases")
    }

    override suspend fun removeEntry(entryId: String) {
        unfaked("removeEntry")
    }

    override suspend fun reorderEntry(
        entryId: String,
        lane: BridgeQueueLane,
        position: ULong,
    ): Boolean = unfaked("reorderEntry")

    override suspend fun playPickedTracks(
        list: BridgeTrackList,
        trackIds: List<String>,
    ): BridgePlayOutcome = unfaked("playPickedTracks")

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

    override suspend fun retryDownload(releaseId: String) {
        unfaked("retryDownload")
    }

    override suspend fun retryDownloads() {
        unfaked("retryDownloads")
    }

    override suspend fun saveSyncConfig(
        configData: BridgeSaveSyncConfig,
        setup: BridgeLibrarySetup?,
    ): BridgeStorageSetup = unfaked("saveSyncConfig")

    override fun seekByRatio(ratio: Double) {
        unfaked("seekByRatio")
    }

    override suspend fun setDownloadsPaused(paused: Boolean) {
        unfaked("setDownloadsPaused")
    }

    override fun setLocalTimeZone(zone: BridgeLocalTimeZone) {
        // The session tells every handle its time zone as it wires up, and no test reads it.
    }

    override fun setMuted(muted: Boolean) {
        unfaked("setMuted")
    }

    override suspend fun setRepeatMode(mode: BridgeRepeatMode) {
        unfaked("setRepeatMode")
    }

    override suspend fun setShuffle(on: Boolean) {
        unfaked("setShuffle")
    }

    override suspend fun setVolume(volume: Float) {
        unfaked("setVolume")
    }

    override fun setVolumeLive(volume: Float) {
        unfaked("setVolumeLive")
    }

    override suspend fun skipToEntry(entryId: String) {
        unfaked("skipToEntry")
    }

    override fun stop() {
        unfaked("stop")
    }

    override suspend fun unpinReleases(releaseIds: List<String>) {
        unfaked("unpinReleases")
    }

    override suspend fun uploadReleases(releaseIds: List<String>): BridgeUploadReleasesOutcome = unfaked("uploadReleases")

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

    override suspend fun castTo(
        deviceId: String,
        prompt: AirPlayCodePromptCallback,
    ) {
        unfaked("castTo")
    }

    override suspend fun setCastEnabled(enabled: Boolean) {
        unfaked("setCastEnabled")
    }

    override suspend fun setCastTranscodeFormat(format: BridgeCastTranscodeFormat) {
        unfaked("setCastTranscodeFormat")
    }

    override fun startCastDiscovery(asker: BridgeBrowsingFor) {
        unfaked("startCastDiscovery")
    }

    override fun stopCastDiscovery(asker: BridgeBrowsingFor) {
        unfaked("stopCastDiscovery")
    }

    override fun stopCasting() {
        unfaked("stopCasting")
    }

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
