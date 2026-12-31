package fm.bae.app.data

import fm.bae.app.BugReports
import fm.bae.app.OpenLibraryHandle
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.map
import fm.bae.screensubscription.pulled
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_albums.BridgeLackedAlbum
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_people.BridgeAlbumLayout
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeCataloguedSection
import uniffi.bae_bridge_people.BridgeLackedWork
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonGallery
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonListing
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonShownText
import uniffi.bae_bridge_people.BridgePersonSourceMenus
import uniffi.bae_bridge_people.BridgePersonSourcePictures
import uniffi.bae_bridge_people.BridgeWorkReleaseSummary
import uniffi.bae_bridge_people.BridgeWorkSections
import uniffi.bae_bridge_playback.BridgeQueueEntry
import uniffi.bae_bridge_playlists.BridgePlaylistCard
import uniffi.bae_bridge_playlists.BridgePlaylistEntryRow
import uniffi.bae_bridge_playlists.BridgePlaylistHead
import uniffi.bae_bridge_playlists.BridgePlaylistListRow
import uniffi.bae_bridge_search.BridgeLibrarySearchSnapshot
import uniffi.bae_bridge_search.LibrarySearchSubscription
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeArtistSummary
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow
import uniffi.bae_bridge_transfers.BridgeTransfersList
import uniffi.bae_bridge_transfers.BridgeTransfersListCountExtra
import uniffi.bae_bridge_transfers.BridgeTransfersListRows

/**
 * One value a detail read delivered: the id it was read for, and that item's detail, or none once
 * no such item exists.
 */
data class DetailDelivery<Id, Value>(
    val id: Id?,
    val value: Value?,
)

/** A delivery that associates a request with its answer, including an absent item. */
private fun <Id : Any, Value : Any> requested(
    id: Id?,
    value: Value?,
): DetailDelivery<Id, Shown<Id, Value?>> =
    DetailDelivery(
        id,
        id?.let { request -> Shown(request, value) },
    )

/** The read of one album page part that answers each request with the request it answers. */
typealias AlbumPageRead<Value> =
    DetailRead<BridgeAlbumDetailRequest, Shown<BridgeAlbumDetailRequest, Value?>>

/**
 * A detail view's live read: the id it shows changes in place, and each value it is pulled for
 * names the id it answers.
 */
interface DetailRead<Id, Value> : PulledSubscription<DetailDelivery<Id, Value>> {
    fun setId(id: Id)
}

private class BridgeDetailRead<Id, Value>(
    private val set: (Id) -> Unit,
    pulls: PulledSubscription<DetailDelivery<Id, Value>>,
) : DetailRead<Id, Value>,
    PulledSubscription<DetailDelivery<Id, Value>> by pulls {
    override fun setId(id: Id) = set(id)
}

/**
 * Opens the library's live browse and detail queries through [OpenLibraryHandle].
 * A list's read that answers another list's rows or count, which core never does, is a bug: it goes to [bugs] and the
 * read fails with it.
 * Image bytes are not here: every image in the app resolves through
 * [fm.bae.app.data.ImageStore], which owns their caching too.
 * Mirrors the macOS `Library` domain service.
 */
@Suppress("TooManyFunctions")
class Library(
    private val handle: OpenLibraryHandle,
    private val bugs: BugReports,
) {
    /** The album grid under one sort and grouping: its view and count, each a live read of its own. */
    fun albumList(
        sortCriteria: List<BridgeSortCriterion>,
        groupByArtist: Boolean,
    ): ListReads<BridgeAlbumAppearance> =
        albumsListReads(
            BridgeAlbumsList.AlbumGrid(sortCriteria, groupByArtist),
            sections =
                if (groupByArtist) {
                    {
                        handle.albumsArea.subscribeAlbumSections(sortCriteria).let { pulled(it::next, it::cancel) }
                    }
                } else {
                    null
                },
            rows = ::albumRows,
        )

    /** The window and count of an album or browse list; [rows] answers null for another list's. */
    private fun <Row> albumsListReads(
        list: BridgeAlbumsList,
        sections: (() -> PulledSubscription<List<BridgeLibraryBrowseSection>>)? = null,
        rows: (BridgeAlbumsListRows) -> List<Row>?,
    ): ListReads<Row> {
        val operation =
            when (list) {
                is BridgeAlbumsList.AlbumGrid -> "Read the album grid"
                is BridgeAlbumsList.Artists -> "Read the artist list"
                is BridgeAlbumsList.Composers -> "Read the composer list"
            }
        return ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.albumsArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = {
                        val own = bugs.ownListAnswer(rows(it.rows), operation)
                        viewDelivery(it.start, own, it.topRowMovedBy).copy(groups = it.groups)
                    },
                ),
            count = {
                handle.albumsArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count ->
                        val own =
                            when (list) {
                                is BridgeAlbumsList.AlbumGrid -> {
                                    count.extra is BridgeAlbumsListCountExtra.AlbumGrid
                                }

                                is BridgeAlbumsList.Artists, is BridgeAlbumsList.Composers -> {
                                    count.extra is BridgeAlbumsListCountExtra.None
                                }
                            }
                        LibraryListCount.Albums(bugs.ownListAnswer(count.takeIf { own }, operation))
                    }
                }
            },
            sections = sections,
        )
    }

    /** The window and count of a transfers list; [rows] answers null for another list's. */
    private fun <Row> transfersListReads(
        list: BridgeTransfersList,
        rows: (BridgeTransfersListRows) -> List<Row>?,
    ): ListReads<Row> {
        val operation =
            when (list) {
                is BridgeTransfersList.Downloads -> "Read the download list"
                is BridgeTransfersList.Storage -> "Read the storage list"
                is BridgeTransfersList.PhoneReleases -> "Read the release list"
            }
        return ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.transfersArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = {
                        viewDelivery(
                            it.start,
                            bugs.ownListAnswer(rows(it.rows), operation),
                            it.topRowMovedBy,
                        )
                    },
                ),
            count = {
                handle.transfersArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count ->
                        val own =
                            when (list) {
                                is BridgeTransfersList.Downloads -> {
                                    count.extra is BridgeTransfersListCountExtra.None
                                }

                                is BridgeTransfersList.Storage, is BridgeTransfersList.PhoneReleases -> {
                                    count.extra is BridgeTransfersListCountExtra.Storage
                                }
                            }
                        LibraryListCount.Transfers(bugs.ownListAnswer(count.takeIf { own }, operation))
                    }
                }
            },
        )
    }

    /** The window and count of one people list; [rows] answers null for another list's. */
    private fun <Row> peopleListReads(
        list: BridgePeopleList,
        rows: (BridgePeopleListRows) -> List<Row>?,
    ): ListReads<Row> {
        val operation =
            when (list) {
                is BridgePeopleList.ComposerPage -> "Read the composer page"
                is BridgePeopleList.PersonSection -> "Read a person's section"
                is BridgePeopleList.ArtistSearch -> "Read the artist search"
                is BridgePeopleList.PersonMerge -> "Read the merge finder"
            }
        return ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.peopleArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = {
                        val own = bugs.ownListAnswer(rows(it.rows), operation)
                        viewDelivery(it.start, own, it.topRowMovedBy, sectionEnd(it.rows))
                    },
                ),
            count = {
                handle.peopleArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Library(count.asListCount()) }
                }
            },
        )
    }

    /**
     * Each detail view keeps one live read, and the view sets that read's id to each item it
     * shows. The album page runs four: the album's head, which takes the album; and its release choices,
     * its shown release and its track list, which take the album, the release the person chose on the
     * page and the track it opens at.
     */
    fun albumHead(): DetailRead<String, BridgeAlbumHead> =
        handle.albumsArea.subscribeAlbumHead().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    fun albumReleaseChoices(): AlbumPageRead<BridgeAlbumReleaseChoices> =
        handle.albumsArea.subscribeAlbumReleaseChoices().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { requested(it.id, it.value) },
            )
        }

    fun albumTrackList(): AlbumPageRead<BridgeAlbumTrackList> =
        handle.albumsArea.subscribeAlbumTrackList().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { requested(it.id, it.value) },
            )
        }

    /** The shown release's detail, read for the same request as the choices. */
    fun albumRelease(): AlbumPageRead<BridgeRelease> =
        handle.albumsArea.subscribeAlbumRelease().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { requested(it.id, it.value) },
            )
        }

    /** The shown release's storage, read for the release the page shows. */
    fun releaseStorage(): DetailRead<String, Shown<String, BridgeReleaseStorageBand?>> =
        handle.albumsArea.subscribeReleaseStorageBand().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { requested(it.id, it.value) },
            )
        }

    /** An album's Details, read for the release the page shows. */
    fun releaseDetails(): DetailRead<String, BridgeReleaseDetails> =
        handle.albumsArea.subscribeReleaseDetails().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    /** A track's Credits, read for the track the sheet shows. */
    fun trackCredits(): DetailRead<String, BridgeTrackCredits> =
        handle.albumsArea.subscribeTrackCredits().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    /**
     * Says that [personId]'s page is open until the result closes, so that core downloads the data the library lacks
     * of them.
     */
    fun openPersonPage(personId: String): AutoCloseable = handle.peopleArea.openPersonPage(personId)

    /** A person's page header, read for the person the page shows; after a merge it shows the person merged into. */
    internal fun personHead(): DetailRead<String, BridgePersonHead> =
        handle.peopleArea.subscribePersonHead().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    /** The text the person editor's fields show, read for the person and library language it asks. */
    fun personEditText(): DetailRead<BridgePersonEditTextRequest, BridgePersonEditText> =
        handle.peopleArea.subscribePersonEditText().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    /** The pictures kept for [personId], in the order they were kept. */
    fun personPictures(personId: String): PulledSubscription<BridgePersonPictures> =
        handle.peopleArea.subscribePersonPictures(personId).let { pulled(it::next, it::cancel) }

    /**
     * The source menus of [personId]'s editor for the library language [language] (none: the library's first), each
     * row as its source answers.
     */
    suspend fun personSourceMenus(
        personId: String,
        language: String?,
    ): PulledSubscription<BridgePersonSourceMenus> =
        handle.peopleArea.subscribePersonSourceMenus(personId, language).let { pulled(it::next, it::cancel) }

    /**
     * The pictures the sources of [personId]'s linked records show, each section as its source answers, each picture
     * with whether a copy of it is kept.
     */
    suspend fun personSourcePictures(personId: String): PulledSubscription<BridgePersonSourcePictures> =
        handle.peopleArea.subscribePersonSourcePictures(personId).let { pulled(it::next, it::cancel) }

    /**
     * What the lightbox over [personId]'s page shows: the kept pictures, then each source's as it answers. The sources
     * are asked while the read is open.
     */
    suspend fun personGallery(personId: String): PulledSubscription<BridgePersonGallery> =
        handle.peopleArea.subscribePersonGallery(personId).let { pulled(it::next, it::cancel) }

    /** Whether the library keeps a copy of the source picture at [address] for [personId]. */
    fun keptSourcePicture(
        personId: String,
        address: String,
    ): PulledSubscription<Boolean> {
        val read = handle.peopleArea.subscribeSourcePictureKept(personId, address)
        return pulled(read::next, read::cancel)
    }

    /** Where the search of [catalog]'s artists listed under [name] stands, from searching to the answer. */
    suspend fun catalogArtistSearch(
        catalog: BridgeLookupCatalog,
        name: String,
    ): PulledSubscription<BridgeCatalogSearchState> =
        handle.peopleArea.subscribeCatalogArtistSearch(catalog, name).let { pulled(it::next, it::cancel) }

    /**
     * The sections the page of [personId] lists, each with how many albums, works or people it lists, how many of them
     * the library holds and how many rows the page shows, and whether the catalogs' lists are saved whole.
     */
    fun personListing(personId: String): PulledSubscription<BridgePersonListing> =
        handle.peopleArea.subscribePersonListing(personId, BridgeAlbumLayout.Rows).let { pulled(it::next, it::cancel) }

    /** The bio and links the page of [personId] shows for a device set to the language [deviceLanguage], a tag. */
    fun personShownText(
        personId: String,
        deviceLanguage: String,
    ): PulledSubscription<BridgePersonShownText> =
        handle.peopleArea.subscribePersonShownText(personId, deviceLanguage).let { pulled(it::next, it::cancel) }

    /**
     * The rows of one section of [personId]'s page: albums for the Albums and role sections, the works with their
     * parts for Works, each with the library's first and then what the catalogs list beyond them, and people for
     * Members and Member of.
     */
    internal fun personSectionList(
        personId: String,
        section: BridgePersonSectionKind,
    ): ListReads<PersonRow> =
        when (val source = section.source) {
            is PersonSectionSource.Membership -> {
                peopleListReads(BridgePeopleList.PersonSection(personId, source.section)) { rows ->
                    (rows as? BridgePeopleListRows.PersonMembers)?.rows?.map(PersonRow::Member)
                }
            }

            is PersonSectionSource.Catalogued -> {
                personListingReads(personId, source.section)
            }
        }

    /** The window and count of the list of [section] of [personId]'s page, with what the catalogs list. */
    private fun personListingReads(
        personId: String,
        section: BridgeCataloguedSection,
    ): ListReads<PersonRow> =
        ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.peopleArea.subscribePersonListingView(personId, section, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = {
                        val own = bugs.ownListAnswer(listedRows(section, it.rows), "Read a person's section")
                        viewDelivery(it.start, own, it.topRowMovedBy, sectionEnd(it.rows))
                    },
                ),
            count = {
                handle.peopleArea.subscribePersonListingCount(personId, section).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Library(count.asListCount()) }
                }
            },
        )

    internal fun lackedAlbum(): DetailRead<String, BridgeLackedAlbum> =
        handle.albumsArea.subscribeLackedAlbum().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun lackedWork(): DetailRead<String, BridgeLackedWork> =
        handle.peopleArea.subscribeLackedWork().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun workHead(): DetailRead<String, BridgeWorkSummary> =
        handle.peopleArea.subscribeWorkHead().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun workParts(): DetailRead<String, List<BridgeWorkSummary>> =
        handle.peopleArea.subscribeWorkParts().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun workReleases(): DetailRead<String, List<BridgeWorkReleaseSummary>> =
        handle.peopleArea.subscribeWorkReleases().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun workTracks(): DetailRead<String, List<BridgeTrackRow>> =
        handle.peopleArea.subscribeWorkTracks().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    internal fun workSections(): DetailRead<String, BridgeWorkSections> =
        handle.peopleArea.subscribeWorkSections().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    fun playlistHead(): DetailRead<String, BridgePlaylistHead> =
        handle.playlistsArea.subscribePlaylistHead().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    fun playlistEntries(): DetailRead<String, List<BridgePlaylistEntryRow>> =
        handle.playlistsArea.subscribePlaylistEntries().let { read ->
            BridgeDetailRead(
                set = read::setId,
                pulls = pulled(read::next, read::cancel).map { DetailDelivery(it.id, it.value) },
            )
        }

    /** Every playlist this device holds, now and after each change. */
    fun playlists(): PulledSubscription<List<BridgePlaylistListRow>> {
        val read = handle.playlistsArea.subscribePlaylists()
        return pulled(read::next, read::cancel)
    }

    /** Whether the device holds no playlist, now and each time that changes. */
    fun playlistsEmpty(): PulledSubscription<Boolean> {
        val read = handle.playlistsArea.subscribePlaylistsEmpty(own = false)
        return pulled(read::next, read::cancel)
    }

    /** The person's own playlists, now and after each change: where Add to playlist can put a track. */
    fun playlistAddTargets(): PulledSubscription<List<BridgePlaylistCard>> {
        val read = handle.playlistsArea.subscribePlaylistAddTargets()
        return pulled(read::next, read::cancel)
    }

    /** Whether the person can make a playlist, now and after each change. */
    fun canCreatePlaylist(): PulledSubscription<Boolean> {
        val read = handle.playlistsArea.subscribeCanCreatePlaylist()
        return pulled(read::next, read::cancel).map { it.canCreate }
    }

    /** The composer list under one sort. */
    internal fun composerList(sortCriterion: BridgeComposerSortCriterion): ListReads<BridgeComposerSummary> =
        albumsListReads(BridgeAlbumsList.Composers(listOf(sortCriterion)), rows = ::composerRows)

    /** The artist list under one sort. */
    internal fun artistList(sortCriterion: BridgeArtistSortCriterion): ListReads<BridgeArtistSummary> =
        albumsListReads(BridgeAlbumsList.Artists(listOf(sortCriterion))) { rows ->
            (rows as? BridgeAlbumsListRows.Artists)?.rows
        }

    /** The people a merge's finder finds for [text], everyone but [personId], each with the sections their page has. */
    internal fun personMergeList(
        personId: String,
        text: String,
    ): ListReads<BridgeMergeCandidate> =
        peopleListReads(
            BridgePeopleList.PersonMerge(personId, text),
            rows = ::personMergeRows,
        )

    /** What merging the people [firstId] and [secondId] shows before anything merges; none once either is gone. */
    fun mergePreview(
        firstId: String,
        secondId: String,
    ): PulledSubscription<BridgeMergePreview?> {
        val read = handle.peopleArea.subscribeMergePreview(firstId, secondId)
        return pulled(read::next, read::cancel)
    }

    /** History's plays, newest first: everyone's with a null [person], else those of the person with that member id. */
    internal fun historyList(person: String?): ListReads<BridgeHistoryPlay> {
        val list = BridgeList.History(person)
        val operation = "Read History"
        return ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = {
                        val own = bugs.ownListAnswer((it.rows as? BridgeListRows.History)?.rows, operation)
                        viewDelivery(it.start, own, it.topRowMovedBy)
                    },
                ),
            count = {
                handle.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count ->
                        val own = count.takeIf { it.extra is BridgeListCountExtra.History }
                        LibraryListCount.Library(bugs.ownListAnswer(own, operation))
                    }
                }
            },
        )
    }

    /** The download queue as the Downloads screen draws it, in the order queued. */
    internal fun downloadList(): ListReads<BridgeDownloadOp> =
        transfersListReads(BridgeTransfersList.Downloads) { rows ->
            (rows as? BridgeTransfersListRows.Downloads)?.rows
        }

    /** The phones' Releases page under [filter], by album title. */
    internal fun phoneReleaseList(filter: BridgePhoneReleaseFilter): ListReads<BridgePhoneReleaseRow> =
        transfersListReads(BridgeTransfersList.PhoneReleases(filter)) { rows ->
            (rows as? BridgeTransfersListRows.PhoneReleases)?.rows
        }

    /** One live library search, whose text changes on the same live query as the person types. */
    internal fun librarySearch(): LibrarySearch =
        handle.search().use { search ->
            BridgeLibrarySearch(search.subscribeLibrarySearch())
        }
}

/** A live library search: point it at a query, and each value it is pulled for names the query it answers. */
internal interface LibrarySearch : PulledSubscription<BridgeLibrarySearchSnapshot> {
    /**
     * Search for [query] from now on, or for nothing when it is null; returns the request revision
     * its answers will carry.
     */
    fun setQuery(query: String?): ULong
}

private class BridgeLibrarySearch(
    private val subscription: LibrarySearchSubscription,
) : LibrarySearch,
    PulledSubscription<BridgeLibrarySearchSnapshot> by pulled(subscription::next, subscription::cancel) {
    override fun setQuery(query: String?): ULong = subscription.setQuery(query)
}

/**
 * The context's tracks after the playing one, in the context lane's own order, or shuffled when [shuffled]: their
 * view and count, each a live read. These reads are of this list alone, so none can answer another's.
 */
fun upcomingListReads(
    handle: OpenLibraryHandle,
    shuffled: Boolean,
): ListReads<BridgeQueueEntry> =
    ListReads(
        view =
            listView(
                subscribe = { shown -> handle.playbackArea.subscribeUpcomingView(shuffled, shown) },
                viewPulls = { pulled(it::next, it::cancel) },
                reportVisible = { view, shown -> view.setVisible(shown) },
                delivery = { viewDelivery(it.start, it.rows, it.topRowMovedBy) },
            ),
        count = {
            handle.playbackArea.subscribeUpcomingCount(shuffled).let {
                pulled(it::next, it::cancel).map { count -> LibraryListCount.Upcoming(count) }
            }
        },
    )

private fun <View, Value, Row> listView(
    subscribe: (BridgeRowsOnScreen) -> View,
    viewPulls: (View) -> PulledSubscription<Value>,
    reportVisible: (View, BridgeRowsOnScreen) -> Unit,
    delivery: (Value) -> ListViewDelivery<Row>,
): (Int, Int) -> ListViewRead<Row> =
    { first, last ->
        // A view opens with no row kept: the screen says so once it has drawn the rows.
        val subscription = subscribe(BridgeRowsOnScreen(first.toULong(), last.toULong(), keepsTopRow = false))
        val pulls = viewPulls(subscription).map(delivery)
        object : ListViewRead<Row>, PulledSubscription<ListViewDelivery<Row>> by pulls {
            override fun setVisible(rows: BridgeRowsOnScreen) = reportVisible(subscription, rows)
        }
    }

/**
 * A view's value as a delivery: the window's [rows] from [start], how far core moved the kept row, and where a
 * person's page ends the list.
 */
private fun <Row> viewDelivery(
    start: ULong,
    rows: List<Row>,
    topRowMovedBy: Long,
    sectionEnd: PersonSectionEnd? = null,
) = ListViewDelivery(start.toInt(), rows, topRowMovedBy.toInt(), sectionEnd)
