package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.albumpage.AlbumPage
import uniffi.bae_bridge_albums.AlbumHeadSubscription
import uniffi.bae_bridge_albums.AlbumPlaceSubscription
import uniffi.bae_bridge_albums.AlbumReleaseChoicesSubscription
import uniffi.bae_bridge_albums.AlbumReleaseSubscription
import uniffi.bae_bridge_albums.AlbumSectionsSubscription
import uniffi.bae_bridge_albums.AlbumSelectionSubscription
import uniffi.bae_bridge_albums.AlbumTrackListSubscription
import uniffi.bae_bridge_albums.AlbumsListCountSubscription
import uniffi.bae_bridge_albums.AlbumsListPageSubscription
import uniffi.bae_bridge_albums.AlbumsListViewSubscription
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeAlbums
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsPagedList
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_albums.LackedAlbumSubscription
import uniffi.bae_bridge_albums.ReleaseDetailsSubscription
import uniffi.bae_bridge_albums.ReleaseGallerySubscription
import uniffi.bae_bridge_albums.ReleaseStorageBandSubscription
import uniffi.bae_bridge_albums.TrackCreditsSubscription
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_albums.NoHandle as AlbumsNoHandle

/** A write of the albums area that the app made to the fake core, with its arguments. */
internal sealed interface AlbumCall {
    data class DeleteAlbum(
        val albumId: String,
    ) : AlbumCall

    data class SetPrimaryRelease(
        val albumId: String,
        val releaseId: String,
    ) : AlbumCall
}

/**
 * Album reads the media browser and album page tests open on their library. An album that has a model in [models]
 * answers its page from the model, so a call that changes the album (a delete, a new primary release, a rating)
 * changes what each read of its page answers next, once the test hands the answers on.
 */
internal class FakeAlbums(
    private val line: AnswerLine?,
    private val albumList: FakeAlbumList,
    private val albumDetails: Map<String, AlbumPage>,
    private val albumTracks: Map<String, List<BridgeListedTrack>>,
    private val releaseDetails: Map<String, BridgeRelease>,
    private val releaseTracks: Map<String, List<BridgeTrack>>,
    private val pinning: FakePinning,
    /** The list a test gives each request, or none for the default grid and the empty composer list. */
    private val listFor: (BridgeAlbumsList) -> FakeList<*>? = { null },
    /** The sections a test gives the grid grouped by artist under a sort. */
    private val sectionsFor: (List<BridgeSortCriterion>) -> List<BridgeLibraryBrowseSection> = { emptyList() },
    private val models: Map<String, AlbumPageModel> = emptyMap(),
) : BridgeAlbums(AlbumsNoHandle) {
    init {
        val both = models.keys.intersect(albumDetails.keys)
        require(both.isEmpty()) { "the fake core has both a model and a fixed page for albums $both" }
    }

    private val deleted = mutableSetOf<String>()

    /** The pages of albums the library lacks, by the item id of the lists that name them, which a test gives. */
    val lackedAlbums = mutableMapOf<String, BridgeLackedAlbum>()

    /** The credits a test gives a track's sheet, by the track's id, in place of the album's own. */
    val trackCredits = mutableMapOf<String, BridgeTrackCredits>()
    private val recorded = mutableListOf<AlbumCall>()
    private val pageReads = mutableListOf<FakeDetailRead<*, *>>()
    private val galleries = mutableListOf<FakeReleaseGallerySubscription>()

    /** The writes the app made to the albums area, in the order they reached the fake. */
    val calls: List<AlbumCall> get() = synchronized(recorded) { recorded.toList() }

    /** The gallery reads the app opened, newest last. */
    val galleryReads: List<FakeReleaseGallerySubscription> get() = synchronized(galleries) { galleries.toList() }

    private fun modelOf(albumId: String): AlbumPageModel? = models[albumId]?.takeIf { synchronized(deleted) { albumId !in deleted } }

    private fun pageOf(request: BridgeAlbumDetailRequest): AlbumPage? =
        modelOf(request.albumId)?.page(request)
            ?: albumDetails[request.albumId]?.takeIf { synchronized(deleted) { request.albumId !in deleted } }

    @Volatile private var currentTrack: FakeCurrentTrack? = null

    /** Mark the row of [track] in each album track list, as core's read does when playback names it. */
    fun markCurrentTrack(track: FakeCurrentTrack?) {
        currentTrack = track
        changed()
    }

    private fun <R : FakeDetailRead<*, *>> R.tracked(): R = also { synchronized(pageReads) { pageReads += it } }

    /** The album the test's model of [albumId] holds, which a test changes the state of, then delivers with [changed]. */
    fun model(albumId: String): AlbumPageModel = checkNotNull(models[albumId]) { "the fake core has no model of album $albumId" }

    /** Each read of an album page, a release's details and a track's credits owes its answer as the state stands now. */
    fun changed() {
        synchronized(pageReads) { pageReads.toList() }.forEach { it.reload() }
    }

    private fun record(call: AlbumCall) {
        synchronized(recorded) { recorded += call }
    }

    private val composerList = FakeComposerList(line)

    /** Each list the app subscribed to, in the order it did, whether its view or its count. */
    val listsOpened = mutableListOf<BridgeAlbumsList>()

    private val lists = mutableMapOf<BridgeAlbumsList, FakeList<*>>()

    private fun opened(list: BridgeAlbumsList): FakeList<*> {
        listsOpened += list
        return lists.getOrPut(list) {
            listFor(list)
                ?: when (list) {
                    is BridgeAlbumsList.AlbumGrid -> albumList
                    is BridgeAlbumsList.Composers -> composerList
                    is BridgeAlbumsList.Artists -> unfaked("the artist list")
                }
        }
    }

    private val albumTrackLists = mutableMapOf<String, FakeList<BridgeListedTrack>>()
    val albumChoicesSubscriptions = mutableListOf<FakeAlbumReleaseChoicesSubscription>()

    override fun close() {}

    override fun subscribeListView(
        list: BridgeAlbumsList,
        rows: BridgeRowsOnScreen,
    ): AlbumsListViewSubscription = opened(list).openView(rows)

    override fun subscribeListCount(list: BridgeAlbumsList): AlbumsListCountSubscription = opened(list).openCount()

    override fun subscribeListPage(
        list: BridgeAlbumsPagedList,
        offset: ULong,
        limit: ULong,
    ): AlbumsListPageSubscription = pagedList(list).openPage(offset, limit)

    override fun subscribeListPageCount(list: BridgeAlbumsPagedList): AlbumsListCountSubscription = pagedList(list).openCount()

    private fun pagedList(list: BridgeAlbumsPagedList): FakeList<*> =
        when (list) {
            is BridgeAlbumsPagedList.AlbumGrid -> albumList
            is BridgeAlbumsPagedList.Composers -> composerList
            is BridgeAlbumsPagedList.AlbumTracks -> albumTrackList(list.albumId)
        }

    override fun subscribeAlbumSections(sortCriteria: List<BridgeSortCriterion>): AlbumSectionsSubscription =
        FakeAlbumSectionsSubscription(line, sectionsFor(sortCriteria))

    override fun subscribeReleaseGallery(): ReleaseGallerySubscription =
        FakeReleaseGallerySubscription(line) { releaseId, focus -> models.values.firstNotNullOfOrNull { it.gallery(releaseId, focus) } }
            .also { synchronized(galleries) { galleries += it } }

    override fun subscribeAlbumHead(): AlbumHeadSubscription =
        FakeAlbumHeadSubscription(
            FakeDetailRead<String, BridgeAlbumHead>(line) {
                pageOf(BridgeAlbumDetailRequest(it, null, null))?.head
            }.tracked(),
        )

    override fun subscribeLackedAlbum(): LackedAlbumSubscription =
        FakeLackedAlbumSubscription(FakeDetailRead<String, BridgeLackedAlbum>(line) { lackedAlbums[it] }.tracked())

    override fun subscribeAlbumReleaseChoices(): AlbumReleaseChoicesSubscription =
        FakeAlbumReleaseChoicesSubscription(
            FakeDetailRead<BridgeAlbumDetailRequest, BridgeAlbumReleaseChoices>(line) { pageOf(it)?.choices }.tracked(),
        ).also(albumChoicesSubscriptions::add)

    override fun subscribeAlbumRelease(): AlbumReleaseSubscription =
        FakeAlbumReleaseSubscription(FakeDetailRead<BridgeAlbumDetailRequest, BridgeRelease>(line) { pageOf(it)?.release }.tracked())

    override fun subscribeAlbumTrackList(): AlbumTrackListSubscription =
        FakeAlbumTrackListSubscription(
            FakeDetailRead<BridgeAlbumDetailRequest, BridgeAlbumTrackList>(line) { pageOf(it)?.trackList?.marked(currentTrack) }.tracked(),
        )

    override fun subscribeReleaseDetails(): ReleaseDetailsSubscription =
        FakeReleaseDetailsSubscription(
            FakeDetailRead<String, BridgeReleaseDetails>(line) { releaseId ->
                models.keys.firstNotNullOfOrNull { modelOf(it)?.details(releaseId) }
            }.tracked(),
        )

    override fun subscribeReleaseStorageBand(): ReleaseStorageBandSubscription =
        FakeReleaseStorageBandSubscription(FakeDetailRead(line, pinning::storageBand)).also(pinning::watch)

    override fun subscribeTrackCredits(): TrackCreditsSubscription =
        FakeTrackCreditsSubscription(
            FakeDetailRead<String, BridgeTrackCredits>(line) { trackId ->
                trackCredits[trackId] ?: models.values.firstNotNullOfOrNull { it.credits(trackId) }
            }.tracked(),
        )

    override suspend fun readReleaseTrack(
        releaseId: String,
        trackId: String,
    ): BridgeListedTrack? =
        releaseDetails[releaseId]?.let { release ->
            releaseTracks[releaseId]?.singleOrNull { it.id == trackId }?.let {
                BridgeFixtures.browseTrack(it.id, release.id, it.title, release.cover)
            }
        }

    override suspend fun readAlbumItem(albumId: String): BridgeAlbum? = albumDetails[albumId]?.album

    override suspend fun readComposerItem(personId: String): BridgeComposerSummary? = null

    override fun subscribeAlbumSelection(): AlbumSelectionSubscription = unfaked("subscribeAlbumSelection")

    override suspend fun deleteRelease(releaseId: String): Boolean = unfaked("deleteRelease")

    override suspend fun deleteAlbum(albumId: String) {
        record(AlbumCall.DeleteAlbum(albumId))
        synchronized(deleted) { deleted += albumId }
        albumList.albums = albumList.albums.filter { it.id != albumId }
        albumList.changed()
        changed()
    }

    override fun subscribeAlbumPlace(
        sortCriteria: List<BridgeSortCriterion>,
        albumId: String,
        groupByArtist: Boolean,
        sectionId: String?,
    ): AlbumPlaceSubscription = unfaked("subscribeAlbumPlace")

    override suspend fun albumIdsBetween(
        sortCriteria: List<BridgeSortCriterion>,
        groupByArtist: Boolean,
        fromAlbumId: String,
        fromSectionId: String?,
        toAlbumId: String,
        toSectionId: String?,
    ): List<String> = unfaked("albumIdsBetween")

    override suspend fun releaseIdsInBrowseOrder(
        sortCriteria: List<BridgeSortCriterion>,
        albumIds: List<String>,
        groupByArtist: Boolean,
    ): List<String> = unfaked("releaseIdsInBrowseOrder")

    override suspend fun setPrimaryRelease(
        albumId: String,
        releaseId: String,
    ) {
        record(AlbumCall.SetPrimaryRelease(albumId, releaseId))
        model(albumId).makePrimary(releaseId)
        changed()
    }

    /** The album [albumId]'s tracks as the bridge lists them, which a test changes and delivers. */
    fun albumTrackList(albumId: String): FakeList<BridgeListedTrack> =
        albumTrackLists.getOrPut(albumId) {
            FakeList(albumTracks[albumId].orEmpty(), { it.trackId }, { BridgeAlbumsListRows.AlbumTracks(it) }, line = line)
        }
}
