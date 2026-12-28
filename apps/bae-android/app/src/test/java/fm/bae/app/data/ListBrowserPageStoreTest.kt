package fm.bae.app.data

import android.os.Looper
import fm.bae.app.BaeRobolectricTestRunner
import fm.bae.app.BridgeFixtures
import fm.bae.app.BugReports
import fm.bae.app.DisplayError
import fm.bae.app.ErrorDisplays
import fm.bae.app.NoErrorDisplays
import fm.bae.app.diagnosticDetail
import fm.bae.app.fakecore.FakeAlbumList
import fm.bae.app.fakecore.FakeAppHandle
import fm.bae.app.fakecore.FakeArtistList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RuntimeEnvironment
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog
import uniffi.bae_bridge_albums.BridgeAlbumsListCount
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsListView
import uniffi.bae_bridge_albums.BridgeArtistSortCriterion
import uniffi.bae_bridge_albums.BridgeArtistSortField
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeErrorCategory
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_shared.BridgeSortCriterion
import uniffi.bae_bridge_shared.BridgeSortDirection
import uniffi.bae_bridge_shared.BridgeSortField

/** Core's answer for a failure that reading again can't get past. */
private object NoErrorDisplaysThatOfferNoRetry : ErrorDisplays by NoErrorDisplays {
    override fun display(error: BridgeException) = DisplayError("failed", error.diagnosticDetail, false)
}

@RunWith(BaeRobolectricTestRunner::class)
@Config(sdk = [35])
class ListBrowserPageStoreTest {
    private val sort = BridgeSortCriterion(BridgeSortField.TITLE, BridgeSortDirection.ASCENDING)

    private fun albums(ids: List<String>) = ids.map { BridgeFixtures.album(id = it) }

    private fun ids(range: IntRange) = range.map { "a%04d".format(it) }

    private class Fixture(
        val list: FakeAlbumList,
        val store: AlbumPageStore,
    ) {
        fun idle() = shadowOf(Looper.getMainLooper()).idle()

        fun ids(range: IntRange): List<String?> = range.map { store.rowAt(it)?.album?.id }
    }

    private fun open(
        albums: List<BridgeAlbum>,
        failure: BridgeException? = null,
        errors: ErrorDisplays = NoErrorDisplays,
        deliverImmediately: Boolean = true,
        countWithoutGrid: Boolean = false,
    ): Fixture {
        val list =
            FakeAlbumList(
                albums,
                deliverImmediately = deliverImmediately,
                windowFailure = failure,
                countWithoutGrid = countWithoutGrid,
            )
        val handle = FakeAppHandle(albumList = list)
        val store =
            AlbumPageStore(
                Library(handle, BugReports()),
                RuntimeEnvironment.getApplication(),
                errors,
                CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate),
            )
        store.screenRows = 30
        store.activate(sort)
        return Fixture(list, store).also { it.idle() }
    }

    private fun rows(
        first: Int,
        last: Int,
    ) = BridgeRowsOnScreen(first.toULong(), last.toULong(), keepsTopRow = false)

    private val readFailed = BridgeException.Diagnostic(BridgeErrorCategory.Database, "read failed")

    /** The failure the page draws in its rows' place, while it draws one. */
    private val AlbumPageStore.failure: PageError? get() = (state as? ListPageState.Failed)?.error

    /** The page waits for its count, then draws from the count alone, with the rows the view has not read yet unread. */
    @Test
    fun thePageWaitsForItsCountThenDrawsFromIt() {
        val fixture = open(albums(ids(0..29)), deliverImmediately = false)
        assertEquals(ListPageState.Waiting, fixture.store.state)

        fixture.list.emitCount()
        fixture.idle()

        assertEquals(ListPageState.Listed(isEmpty = false), fixture.store.state)
        assertEquals(30, fixture.store.totalCount)
        assertNull(fixture.store.rowAt(0))
    }

    /** A list whose count answers none is empty, whatever its view holds. */
    @Test
    fun aListWhoseCountIsNoneIsEmpty() {
        val fixture = open(emptyList())

        assertEquals(ListPageState.Listed(isEmpty = true), fixture.store.state)
    }

    /** A count without what the grid's count always carries is a bug: the page shows a failed read, reported once. */
    @Test
    fun aCountWithoutTheGridsExtraFailsTheRead() {
        val fixture = open(albums(ids(0..29)), countWithoutGrid = true)

        assertTrue(fixture.store.state is ListPageState.Failed)
        val report = ShadowLog.getLogsForTag("bae.BugReports").single()
        assertEquals("bug: Read the album grid failed", report.msg.lineSequence().first())
    }

    /** The artist list over [artists], open and answered, its failures handled as the open library's scope handles them. */
    private fun openArtists(artists: FakeArtistList): ArtistPageStore {
        val bugs = BugReports()
        val store =
            ArtistPageStore(
                Library(FakeAppHandle(albumLists = { artists }), bugs),
                RuntimeEnvironment.getApplication(),
                NoErrorDisplaysThatOfferNoRetry,
                CoroutineScope(SupervisorJob() + Dispatchers.Main.immediate + bugs.handler),
            )
        store.activate(BridgeArtistSortCriterion(BridgeArtistSortField.NAME, BridgeSortDirection.ASCENDING))
        idle()
        return store
    }

    private fun idle() = shadowOf(Looper.getMainLooper()).idle()

    private fun oneArtist() = FakeArtistList(null, listOf(BridgeFixtures.artistSummary("artist-1", "Artist 1")))

    /** The one bug reported, as its log line names it. */
    private fun reportedBug() =
        ShadowLog
            .getLogsForTag("bae.BugReports")
            .single()
            .msg
            .lineSequence()
            .first()

    /**
     * Rows of another list are a bug: the page shows a failed read, reported once, which offers no Retry, as core offers
     * none for a bug. The list reads again when the person leaves it and comes back.
     */
    @Test
    fun rowsOfAnotherListFailTheReadUntilTheListOpensAgain() {
        val artists = oneArtist()
        val store = openArtists(artists)

        artists.views.single().deliver(
            BridgeAlbumsListView(0uL, BridgeAlbumsListRows.Albums(emptyList()), emptyList(), emptyList(), 0L),
        )
        idle()

        val failed = store.state as ListPageState.Failed
        // Core's line for the failure, in place of the list's headline.
        assertEquals("failed", failed.error.error.line)
        assertEquals(false, failed.error.error.offersRetry)
        assertEquals("bug: Read the artist list failed", reportedBug())

        store.deactivate()
        store.activate(BridgeArtistSortCriterion(BridgeArtistSortField.NAME, BridgeSortDirection.ASCENDING))
        idle()

        assertEquals(ListPageState.Listed(isEmpty = false), store.state)
        assertEquals("artist-1", store.rowAt(0)?.personId)
    }

    /** A count that carries what another list's count does is a bug too. */
    @Test
    fun aCountOfAnotherListFailsTheRead() {
        val artists = oneArtist()
        val store = openArtists(artists)

        artists.counts.single().deliver(
            BridgeAlbumsListCount(1uL, 1uL, BridgeAlbumsListCountExtra.AlbumGrid(true, false, true)),
        )
        idle()

        assertTrue(store.state is ListPageState.Failed)
        assertEquals("bug: Read the artist list failed", reportedBug())
    }

    /** The store opens the list's view with as many rows on screen as the screen fits, before any row arrives. */
    @Test
    fun theViewOpensWithTheRowsTheScreenFits() {
        val fixture = open(albums(ids(0..199)))

        assertEquals(
            listOf(0..29),
            fixture.list.views
                .single()
                .reported,
        )
        assertEquals(ids(0..89), fixture.ids(0..89))
        assertNull(fixture.store.rowAt(90))
    }

    /** The store tells core the rows on screen once for each change, and draws each row at the window's start plus its place. */
    @Test
    fun theStoreReportsEachChangeOfTheRowsOnScreenOnce() {
        val fixture = open(albums(ids(0..999)))

        fixture.store.reportRowsOnScreen(rows(900, 909))
        fixture.store.reportRowsOnScreen(rows(900, 909))
        fixture.idle()

        assertEquals(
            listOf(0..29, 900..909),
            fixture.list.views
                .single()
                .reported,
        )
        assertEquals(ids(890..919), fixture.ids(890..919))
        assertNull(fixture.store.rowAt(0))
    }

    /** A view that answers before the count lays out rows through the last one it delivered. */
    @Test
    fun theScreenLaysOutRowsThroughTheLastDeliveredWhileTheCountIsBehind() {
        val fixture = open(albums(ids(0..9)))

        fixture.list.albums = albums(ids(0..19))
        fixture.list.views
            .single()
            .deliver()
        fixture.idle()

        assertEquals(10, fixture.store.totalCount)
        assertEquals(20, fixture.store.positionCount)
    }

    /** Rows inserted above the rows on screen move the window's start: each row the screen shows sits one place lower. */
    @Test
    fun anInsertAboveTheRowsOnScreenKeepsTheirRowsOnePlaceLower() {
        val fixture = open(albums(ids(0..199)))
        fixture.store.reportRowsOnScreen(rows(100, 109))
        fixture.idle()
        assertEquals(ids(100..109), fixture.ids(100..109))

        fixture.list.albums = albums((ids(0..199) + "a0000a").sorted())
        fixture.list.changed()
        fixture.idle()

        assertEquals(ids(100..109), fixture.ids(101..110))
    }

    @Test
    fun twoEqualMovesAddUp() {
        val fixture = open(albums(ids(0..29)))
        val view = fixture.list.views.single()
        val drawn = fixture.store.topRowMovedBy
        val moved = BridgeAlbumsListView(0uL, BridgeAlbumsListRows.Albums(emptyList()), emptyList(), emptyList(), 5L)

        repeat(2) {
            view.deliver(moved)
            fixture.idle()
        }

        assertEquals(10, fixture.store.topRowMovedBy?.since(drawn))
    }

    @Test
    fun theRowsOfTheViewAreItsLastValueOnly() {
        val fixture = open(albums(ids(0..29)))
        assertEquals(ids(0..29), fixture.ids(0..29))

        fixture.list.albums = albums(ids(0..9))
        fixture.list.changed()
        fixture.idle()

        assertEquals(ids(0..9), fixture.ids(0..9))
        assertNull(fixture.store.rowAt(10))
        assertEquals(ListPageState.Listed(isEmpty = false), fixture.store.state)
        assertEquals(10, fixture.store.totalCount)
    }

    /** A stopped list shows its rows again for the sort it read, and waits for its reads under another sort. */
    @Test
    fun aStoppedListKeepsItsRowsOnlyForTheSortItRead() {
        val fixture = open(albums(ids(0..29)), deliverImmediately = false)
        fixture.list.emitCount()
        fixture.idle()

        fixture.store.deactivate()
        fixture.store.activate(sort)
        assertEquals(ListPageState.Listed(isEmpty = false), fixture.store.state)
        assertEquals(30, fixture.store.totalCount)

        fixture.store.deactivate()
        fixture.store.activate(BridgeSortCriterion(BridgeSortField.TITLE, BridgeSortDirection.DESCENDING))
        assertEquals(ListPageState.Waiting, fixture.store.state)
    }

    /** A new sort keeps the rows drawn until the new sort's reads answer, then draws theirs and ends the old reads. */
    @Test
    fun aNewSortKeepsTheRowsDrawnUntilItsReadsAnswer() {
        val fixture = open(albums(ids(0..29)), deliverImmediately = false)
        fixture.list.changed()
        fixture.idle()
        val old = fixture.list.views.single()

        fixture.store.activate(BridgeSortCriterion(BridgeSortField.TITLE, BridgeSortDirection.DESCENDING))
        fixture.idle()
        assertEquals(ListPageState.Listed(isEmpty = false), fixture.store.state)
        assertEquals(30, fixture.store.totalCount)
        assertEquals(ids(0..29), fixture.ids(0..29))
        assertFalse(old.cancelled)

        fixture.list.albums = albums(ids(0..9))
        fixture.list.views
            .last()
            .deliver()
        fixture.list.counts
            .last()
            .deliver()
        fixture.idle()

        assertEquals(ListPageState.Listed(isEmpty = false), fixture.store.state)
        assertEquals(10, fixture.store.totalCount)
        assertEquals(ids(0..9), fixture.ids(0..9))
        assertTrue(old.cancelled)
    }

    @Test
    fun aReplacedListsReadsCannotWriteIntoItsReplacement() {
        val fixture = open(albums(ids(0..29)))
        val old = fixture.list.views.first()

        fixture.store.activate(BridgeSortCriterion(BridgeSortField.TITLE, BridgeSortDirection.DESCENDING))
        fixture.idle()
        val staleAlbum = BridgeFixtures.album(id = "stale")
        old.deliver(
            BridgeAlbumsListView(
                0uL,
                BridgeAlbumsListRows.Albums(listOf(BridgeAlbumAppearance(staleAlbum, false, staleAlbum.artistLine))),
                emptyList(),
                emptyList(),
                0L,
            ),
        )
        fixture.idle()

        assertTrue(old.cancelled)
        assertEquals(ids(0..29), fixture.ids(0..29))
    }

    /** A read that fails after rows arrived replaces them with the failure, and the read's next value replaces it. */
    @Test
    fun aLaterFailedReadReplacesTheRowsUntilTheReadAnswersAgain() {
        val fixture = open(albums(ids(0..29)))

        fixture.list.windowFailure = readFailed
        fixture.list.changed()
        fixture.idle()

        assertEquals(
            "Could not load your library.",
            fixture.store.failure
                ?.error
                ?.line,
        )
        assertEquals(List(30) { null }, fixture.ids(0..29))

        fixture.list.windowFailure = null
        fixture.list.changed()
        fixture.idle()

        assertNull(fixture.store.failure)
        assertEquals(ids(0..29), fixture.ids(0..29))
    }

    /** The view answering leaves a failed count's failure in place: the failure goes once the count answers. */
    @Test
    fun aFailedCountStandsUntilTheCountAnswers() {
        val fixture = open(albums(ids(0..29)))

        fixture.list.countFailure = readFailed
        fixture.list.changed()
        fixture.idle()
        assertNotNull(fixture.store.failure)

        fixture.list.countFailure = null
        fixture.list.emitCount()
        fixture.idle()
        assertNull(fixture.store.failure)
    }

    @Test
    fun aFirstReadThatFailsSaysTheLibraryDidntLoad() {
        val fixture = open(albums(ids(0..29)), failure = readFailed)

        assertEquals(
            "Could not load your library.",
            fixture.store.failure
                ?.error
                ?.line,
        )
    }

    /** When core says that reading again cannot fix the failure, such as a damaged database, the store offers no Retry. */
    @Test
    fun aFailedReadNoRetryGetsPastOffersNone() {
        val fixture =
            open(
                albums(ids(0..29)),
                failure = BridgeException.Diagnostic(BridgeErrorCategory.DatabaseDamaged, "damaged"),
                errors = NoErrorDisplaysThatOfferNoRetry,
            )

        assertEquals(
            false,
            fixture.store.failure
                ?.error
                ?.offersRetry,
        )
    }
}
