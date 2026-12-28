package fm.bae.app.data

import fm.bae.app.BugReports
import fm.bae.app.OpenLibraryHandle
import fm.bae.screensubscription.PulledSubscription
import fm.bae.screensubscription.map
import fm.bae.screensubscription.pulled
import uniffi.bae_bridge.BridgeListCount
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge.BridgeListRows
import uniffi.bae_bridge.BridgePagedList
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsPagedList
import uniffi.bae_bridge_albums.BridgeComposerSortCriterion
import uniffi.bae_bridge_people.BridgeComposerDetailRow
import uniffi.bae_bridge_people.BridgePeopleListRows
import uniffi.bae_bridge_people.BridgePeoplePagedList
import uniffi.bae_bridge_people.BridgeWorkChild
import uniffi.bae_bridge_search.BridgeAlbumSearchResult
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeListedTrack
import uniffi.bae_bridge_shared.BridgeSortCriterion

/**
 * The library's lists as a media browser reads them, a page at a time: each page a live read of the rows from the
 * row at its first place, and each list's count. A page's rows or a count that answer another list's, which core never
 * does, are a bug: it goes to [bugs] and that read fails with it.
 */
class PagedLists(
    private val handle: OpenLibraryHandle,
    private val bugs: BugReports,
) {
    /**
     * The reads of [list] a media browser shows a page at a time, taking each page's rows out of the variant of
     * [BridgeListRows] they come in; [rows] answers null for another list's.
     */
    private fun <Row> pageReads(
        list: BridgePagedList,
        rows: (BridgeListRows) -> List<Row>?,
    ): PageReads<Row> {
        val operation =
            when (list) {
                is BridgePagedList.SearchAlbums -> "Read the album search"
            }
        return pageReads(
            subscribePage = { offset, limit ->
                handle.subscribeListPage(list, offset, limit).let { pulled(it::next, it::cancel) }
            },
            count = {
                handle.subscribeListPageCount(list).let {
                    pulled(it::next, it::cancel).map { count ->
                        bugs.ownListAnswer(count.takeIf { it.extra is BridgeListCountExtra.None }, operation)
                    }
                }
            },
            operation = operation,
            rows = rows,
        )
    }

    /** The page and count of an album or browse list; [rows] answers null for another list's. */
    private fun <Row> albumsPageReads(
        list: BridgeAlbumsPagedList,
        rows: (BridgeAlbumsListRows) -> List<Row>?,
    ): PageReads<Row> {
        val operation =
            when (list) {
                is BridgeAlbumsPagedList.AlbumGrid -> "Read the album grid"
                is BridgeAlbumsPagedList.Composers -> "Read the composer list"
                is BridgeAlbumsPagedList.AlbumTracks -> "Read an album's tracks"
            }
        return pageReads(
            subscribePage = { offset, limit ->
                handle.albumsArea.subscribeListPage(list, offset, limit).let { pulled(it::next, it::cancel) }
            },
            count = {
                handle.albumsArea.subscribeListPageCount(list).let {
                    pulled(it::next, it::cancel).map { count ->
                        val own =
                            when (list) {
                                is BridgeAlbumsPagedList.AlbumGrid -> {
                                    count.extra is BridgeAlbumsListCountExtra.AlbumGrid
                                }

                                is BridgeAlbumsPagedList.Composers, is BridgeAlbumsPagedList.AlbumTracks -> {
                                    count.extra is BridgeAlbumsListCountExtra.None
                                }
                            }
                        val answered = bugs.ownListAnswer(count.takeIf { own }, operation)
                        BridgeListCount(answered.rows, answered.items, BridgeListCountExtra.None)
                    }
                }
            },
            operation = operation,
            rows = rows,
        )
    }

    /** The page and count of a people list; [rows] answers null for another list's. */
    private fun <Row> peoplePageReads(
        list: BridgePeoplePagedList,
        rows: (BridgePeopleListRows) -> List<Row>?,
    ): PageReads<Row> {
        val operation =
            when (list) {
                is BridgePeoplePagedList.ComposerPage -> "Read the composer page"
                is BridgePeoplePagedList.WorkChildren -> "Read a work's children"
            }
        return pageReads(
            subscribePage = { offset, limit ->
                handle.peopleArea.subscribeListPage(list, offset, limit).let { pulled(it::next, it::cancel) }
            },
            count = {
                handle.peopleArea.subscribeListPageCount(list).let {
                    pulled(it::next, it::cancel).map { count -> count.asListCount() }
                }
            },
            operation = operation,
            rows = rows,
        )
    }

    private fun <Value, Row> pageReads(
        subscribePage: (ULong, ULong) -> PulledSubscription<Value>,
        count: () -> PulledSubscription<BridgeListCount>,
        operation: String,
        rows: (Value) -> List<Row>?,
    ): PageReads<Row> =
        PageReads(
            page = { offset, limit ->
                subscribePage(offset.toULong(), limit.toULong()).map { bugs.ownListAnswer(rows(it), operation) }
            },
            count = count,
        )

    /** The album grid under one sort, flat, a page at a time. */
    fun albumPages(sortCriteria: List<BridgeSortCriterion>): PageReads<BridgeAlbumAppearance> =
        albumsPageReads(BridgeAlbumsPagedList.AlbumGrid(sortCriteria), ::albumRows)

    /** The composer list under one sort, a page at a time. */
    fun composerPages(sortCriterion: BridgeComposerSortCriterion): PageReads<BridgeComposerSummary> =
        albumsPageReads(BridgeAlbumsPagedList.Composers(listOf(sortCriterion)), ::composerRows)

    /** One composer's page rows, a page at a time. */
    fun composerPagePages(personId: String): PageReads<BridgeComposerDetailRow> =
        peoplePageReads(BridgePeoplePagedList.ComposerPage(personId), ::composerPageRows)

    /** The albums library search lists for [query] as a media browser lists them, in title order. */
    fun searchAlbumPages(query: String): PageReads<BridgeAlbumSearchResult> =
        pageReads(BridgePagedList.SearchAlbums(query)) { rows ->
            (rows as? BridgeListRows.SearchAlbums)?.rows
        }

    /** The album [albumId]'s tracks as a media browser lists them: its main release's, in playing order. */
    fun albumTrackPages(albumId: String): PageReads<BridgeListedTrack> =
        albumsPageReads(BridgeAlbumsPagedList.AlbumTracks(albumId)) { rows ->
            (rows as? BridgeAlbumsListRows.AlbumTracks)?.rows
        }

    /** The work [workId]'s children as a media browser lists them: its parts, then the releases that perform it. */
    fun workChildPages(workId: String): PageReads<BridgeWorkChild> =
        peoplePageReads(BridgePeoplePagedList.WorkChildren(workId)) { rows ->
            (rows as? BridgePeopleListRows.WorkChildren)?.rows
        }
}
