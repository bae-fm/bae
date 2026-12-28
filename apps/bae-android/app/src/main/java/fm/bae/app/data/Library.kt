package fm.bae.app.data

import fm.bae.app.BugReports
import fm.bae.app.OpenLibraryHandle
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.map
import fm.bae.screensubscription.pulled
import uniffi.bae_bridge.BridgeHistoryPlay
import uniffi.bae_bridge.BridgeList
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge_albums.BridgeAlbumDetailRequest
import uniffi.bae_bridge_albums.BridgeAlbumHead
import uniffi.bae_bridge_albums.BridgeAlbumReleaseChoices
import uniffi.bae_bridge_albums.BridgeAlbumTrackList
import uniffi.bae_bridge_albums.BridgeAlbumsList
import uniffi.bae_bridge_albums.BridgeAlbumsListCount
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_albums.BridgeRelease
import uniffi.bae_bridge_albums.BridgeReleaseDetails
import uniffi.bae_bridge_albums.BridgeReleaseStorageBand
import uniffi.bae_bridge_albums.BridgeTrackCredits
import uniffi.bae_bridge_people.BridgeCatalogSearchState
import uniffi.bae_bridge_people.BridgeMergeCandidate
import uniffi.bae_bridge_people.BridgeMergePreview
import uniffi.bae_bridge_people.BridgePeopleList
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePersonEditText
import uniffi.bae_bridge_people.BridgePersonEditTextRequest
import uniffi.bae_bridge_people.BridgePersonHead
import uniffi.bae_bridge_people.BridgePersonPictures
import uniffi.bae_bridge_people.BridgePersonSectionKind
import uniffi.bae_bridge_people.BridgePersonSections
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
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeLookupCatalog
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeTrackRow
import uniffi.bae_bridge_shared.BridgeWorkSummary
import uniffi.bae_bridge_transfers.BridgeDownloadOp
import uniffi.bae_bridge_transfers.BridgePhoneReleaseFilter
import uniffi.bae_bridge_transfers.BridgePhoneReleaseRow
import uniffi.bae_bridge_transfers.BridgeTransfersList
import uniffi.bae_bridge_transfers.BridgeTransfersListCount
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
 * Image bytes are not here: every image in the app resolves through
 * [fm.bae.app.data.ImageStore], which owns their caching too.
 * Mirrors the macOS `Library` domain service.
 */
@Suppress("TooManyFunctions")
class Library(
    private val handle: OpenLibraryHandle,
) {
    /**
     * The album grid under one sort and grouping: its view and count, each a live read of its own. A count without
     * what the grid's count carries is a bug, which goes to [bugs], and the read fails with it.
     */
    fun albumList(
        sortCriteria: List<BridgeSortCriterion>,
        groupByArtist: Boolean,
        bugs: BugReports,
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
            counted = { count ->
                ownListAnswer(
                    count.takeIf { it.extra is BridgeAlbumsListCountExtra.AlbumGrid },
                    "Read the album grid",
                    "the album grid's count does not say whether it is grouped",
                    bugs,
                )
            },
            rows = ::albumRows,
        )

    /**
     * The context's tracks after the playing one, in the context lane's own order, or shuffled when [shuffled]: their
     * view and count, each a live read.
     */
    fun upcomingList(shuffled: Boolean): ListReads<BridgeQueueEntry> =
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

    /** The reads of [list], taking its rows out of the variant of [BridgeListRows] they come in. */
    fun <Row> listReads(
        list: BridgeList,
        sections: (() -> PulledSubscription<List<BridgeLibraryBrowseSection>>)? = null,
        rows: (BridgeListRows) -> List<Row>,
    ): ListReads<Row> =
        ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = { viewDelivery(it.start, rows(it.rows), it.topRowMovedBy) },
                ),
            count = {
                handle.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Library(count) }
                }
            },
            sections = sections,
        )

    /** The window and count of an album or browse list, whose count [counted] takes as it arrives. */
    private fun <Row> albumsListReads(
        list: BridgeAlbumsList,
        sections: (() -> PulledSubscription<List<BridgeLibraryBrowseSection>>)? = null,
        counted: (BridgeAlbumsListCount) -> BridgeAlbumsListCount = { it },
        rows: (BridgeAlbumsListRows) -> List<Row>,
    ): ListReads<Row> =
        ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.albumsArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = { viewDelivery(it.start, rows(it.rows), it.topRowMovedBy).copy(groups = it.groups) },
                ),
            count = {
                handle.albumsArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Albums(counted(count)) }
                }
            },
            sections = sections,
        )

    /** The window and count of a transfers list, whose count [counted] takes as it arrives. */
    private fun <Row> transfersListReads(
        list: BridgeTransfersList,
        counted: (BridgeTransfersListCount) -> BridgeTransfersListCount = { it },
        rows: (BridgeTransfersListRows) -> List<Row>,
    ): ListReads<Row> =
        ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.transfersArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = { viewDelivery(it.start, rows(it.rows), it.topRowMovedBy) },
                ),
            count = {
                handle.transfersArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Transfers(counted(count)) }
                }
            },
        )

    /** The window and count of one people list. */
    private fun <Row> peopleListReads(
        list: BridgePeopleList,
        rows: (BridgePeopleListRows) -> List<Row>,
    ): ListReads<Row> =
        ListReads(
            view =
                listView(
                    subscribe = { shown -> handle.peopleArea.subscribeListView(list, shown) },
                    viewPulls = { pulled(it::next, it::cancel) },
                    reportVisible = { view, shown -> view.setVisible(shown) },
                    delivery = { viewDelivery(it.start, rows(it.rows), it.topRowMovedBy, sectionEnd(it.rows)) },
                ),
            count = {
                handle.peopleArea.subscribeListCount(list).let {
                    pulled(it::next, it::cancel).map { count -> LibraryListCount.Library(count.asListCount()) }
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

    /** The sections the page of [personId] has, with their counts and how many rows the page shows of each. */
    fun personSections(personId: String): PulledSubscription<BridgePersonSections> =
        handle.peopleArea.subscribePersonSections(personId, PHONE_TILES_PER_ROW).let { pulled(it::next, it::cancel) }

    /** The bio and links the page of [personId] shows for a device set to the language [deviceLanguage], a tag. */
    fun personShownText(
        personId: String,
        deviceLanguage: String,
    ): PulledSubscription<BridgePersonShownText> =
        handle.peopleArea.subscribePersonShownText(personId, deviceLanguage).let { pulled(it::next, it::cancel) }

    /**
     * The rows of one section of [personId]'s page: albums for the Albums and role sections, the works with their
     * parts for Works, people for Members and Member of. Rows of another list are a bug, which goes to [bugs], and the
     * read fails with it.
     */
    internal fun personSectionList(
        personId: String,
        section: BridgePersonSectionKind,
        bugs: BugReports,
    ): ListReads<PersonRow> =
        peopleListReads(BridgePeopleList.PersonSection(personId, section)) { rows ->
            val sectionRows: List<PersonRow>? =
                when (section) {
                    BridgePersonSectionKind.Works -> {
                        (rows as? BridgePeopleListRows.PersonWorks)?.rows?.map(PersonRow::Work)
                    }

                    BridgePersonSectionKind.Members, BridgePersonSectionKind.MemberOf -> {
                        (rows as? BridgePeopleListRows.PersonMembers)?.rows?.map(PersonRow::Member)
                    }

                    else -> {
                        (rows as? BridgePeopleListRows.Albums)?.rows?.map(PersonRow::Album)
                    }
                }
            ownListAnswer(
                sectionRows,
                "Read a person's section",
                "a person's section delivered rows of another list",
                bugs,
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
            (rows as? BridgeAlbumsListRows.Artists)?.rows ?: error("the artist list delivered rows of another list")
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
    internal fun historyList(person: String?): ListReads<BridgeHistoryPlay> =
        listReads(BridgeList.History(person)) { rows ->
            (rows as? BridgeListRows.History)?.rows ?: error("History delivered rows of another list")
        }

    /** The download queue as the Downloads screen draws it, in the order queued. */
    internal fun downloadList(): ListReads<BridgeDownloadOp> =
        transfersListReads(BridgeTransfersList.Downloads) { rows ->
            (rows as? BridgeTransfersListRows.Downloads)?.rows
                ?: error("the download queue delivered rows of another list")
        }

    /**
     * The phones' Releases page under [filter], by album title. Rows of another list, or a count without the
     * releases' total size, are a bug, which goes to [bugs], and the read fails with it.
     */
    internal fun phoneReleaseList(
        filter: BridgePhoneReleaseFilter,
        bugs: BugReports,
    ): ListReads<BridgePhoneReleaseRow> =
        transfersListReads(
            BridgeTransfersList.PhoneReleases(filter),
            rows = { rows ->
                ownListAnswer(
                    (rows as? BridgeTransfersListRows.PhoneReleases)?.rows,
                    "Read the release list",
                    "the release list delivered rows of another list",
                    bugs,
                )
            },
            counted = { count ->
                ownListAnswer(
                    count.takeIf { it.extra is BridgeTransfersListCountExtra.Storage },
                    "Read the release list",
                    "the release list's count has no total size",
                    bugs,
                )
            },
        )

    /** One live library search, whose text changes on the same live query as the person types. */
    internal fun librarySearch(): LibrarySearch =
        handle.search().use { search ->
            BridgeLibrarySearch(search.subscribeLibrarySearch())
        }
}

/**
 * [answer], which is null when a list's read answered without what core always gives it. That is a bug of
 * [operation], which goes to [bugs] as [problem], and the read fails with it.
 */
private fun <Answer : Any> ownListAnswer(
    answer: Answer?,
    operation: String,
    problem: String,
    bugs: BugReports,
): Answer {
    if (answer != null) return answer
    val error = BridgeException.Diagnostic(BridgeErrorCategory.Internal, problem)
    // The page shows the failed read, which says that something went wrong.
    bugs.reportShownInPlace(operation, error)
    throw error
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

/** How many tiles fit in a row of a phone's page: its tiles are rows. */
private const val PHONE_TILES_PER_ROW = 1UL
