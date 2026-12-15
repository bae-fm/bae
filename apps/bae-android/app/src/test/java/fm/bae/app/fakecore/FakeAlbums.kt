package fm.bae.app.fakecore

import fm.bae.app.BridgeFixtures
import fm.bae.app.ui.albumdetail.AlbumPage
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
import uniffi.bae_bridge_albums.BridgeAlbums
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsPagedList
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeTrack
import uniffi.bae_bridge_albums.ReleaseDetailsSubscription
import uniffi.bae_bridge_albums.ReleaseGallerySubscription
import uniffi.bae_bridge_albums.ReleaseStorageBandSubscription
import uniffi.bae_bridge_albums.TrackCreditsSubscription
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_albums.NoHandle as AlbumsNoHandle

/** Album reads the media browser and album page tests open on their library. */
internal class FakeAlbums(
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
) : BridgeAlbums(AlbumsNoHandle) {
    private val composerList = FakeComposerList()

    /** Each list the app subscribed to, in the order it did, whether its view or its count. */
    val listsOpened = mutableListOf<BridgeAlbumsList>()

    /** The sorts the app asked the grouped grid's sections for, in order. */
    val sectionsOpened = mutableListOf<List<BridgeSortCriterion>>()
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
        first: ULong,
        last: ULong,
    ): AlbumsListViewSubscription = opened(list).openView(first, last)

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

    override fun subscribeAlbumSections(sortCriteria: List<BridgeSortCriterion>): AlbumSectionsSubscription {
        sectionsOpened += sortCriteria
        return FakeAlbumSectionsSubscription(sectionsFor(sortCriteria))
    }

    override fun subscribeReleaseGallery(): ReleaseGallerySubscription = unfaked("subscribeReleaseGallery")

    override fun subscribeAlbumHead(): AlbumHeadSubscription = FakeAlbumHeadSubscription(FakeDetailRead { albumDetails[it]?.head })

    override fun subscribeAlbumReleaseChoices(): AlbumReleaseChoicesSubscription =
        FakeAlbumReleaseChoicesSubscription(FakeDetailRead { albumDetails[it.albumId]?.choices })
            .also(albumChoicesSubscriptions::add)

    override fun subscribeAlbumRelease(): AlbumReleaseSubscription =
        FakeAlbumReleaseSubscription(FakeDetailRead { albumDetails[it.albumId]?.release })

    override fun subscribeAlbumTrackList(): AlbumTrackListSubscription =
        FakeAlbumTrackListSubscription(FakeDetailRead { albumDetails[it.albumId]?.trackList })

    override fun subscribeReleaseDetails(): ReleaseDetailsSubscription = FakeReleaseDetailsSubscription(FakeDetailRead { null })

    override fun subscribeReleaseStorageBand(): ReleaseStorageBandSubscription =
        FakeReleaseStorageBandSubscription(FakeDetailRead(pinning::storageBand)).also(pinning::watch)

    override fun subscribeTrackCredits(): TrackCreditsSubscription = FakeTrackCreditsSubscription(FakeDetailRead { null })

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

    override suspend fun deleteRelease(releaseId: String) {
        unfaked("deleteRelease")
    }

    override suspend fun deleteAlbum(albumId: String) {
        unfaked("deleteAlbum")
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
        unfaked("setPrimaryRelease")
    }

    /** The album [albumId]'s tracks as the bridge lists them, which a test changes and delivers. */
    fun albumTrackList(albumId: String): FakeList<BridgeListedTrack> =
        albumTrackLists.getOrPut(albumId) {
            FakeList(albumTracks[albumId].orEmpty(), { it.trackId }, { BridgeAlbumsListRows.AlbumTracks(it) })
        }
}
