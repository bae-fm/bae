package fm.bae.app.fakecore

import kotlinx.coroutines.CompletableDeferred
import uniffi.bae_bridge_albums.AlbumsListCountSubscription
import uniffi.bae_bridge_albums.AlbumsListPageSubscription
import uniffi.bae_bridge_albums.AlbumsListViewSubscription
import uniffi.bae_bridge_albums.BridgeAlbumsListCount
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListRows
import uniffi.bae_bridge_albums.BridgeAlbumsListView
import uniffi.bae_bridge_albums.NoHandle
import uniffi.bae_bridge_shared.BridgeAlbum
import uniffi.bae_bridge_shared.BridgeAlbumAppearance
import uniffi.bae_bridge_shared.BridgeComposerSummary
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen

/**
 * A list as the bridge lists it, over [rows] in the order of their ids. Its view answers the way core's does: it
 * places its window around the rows on screen with [fakeWindow] and holds the window at its first row's id, so rows
 * inserted above it move the window's start and not its rows. While the screen keeps its top row, the view moves the
 * rows on screen with that row, places its window where they now are, and says how far the row moved. Its pages answer the way core's do:
 * the rows at the page's places, none past the list's end. The fake keeps every view, page and count the handle opened so a test can
 * change the list and deliver the change.
 */
internal open class FakeList<Row>(
    rows: List<Row>,
    private val idOf: (Row) -> String,
    private val wrap: (List<Row>) -> BridgeAlbumsListRows,
    extra: (Int) -> BridgeAlbumsListCountExtra = { BridgeAlbumsListCountExtra.None },
    /** Whether a read answers when the handle opens it. Otherwise the test delivers with [changed]. */
    deliverImmediately: Boolean = true,
    /** The failure each view or page answers with instead of its rows. */
    windowFailure: BridgeException? = null,
    /** The failure each count answers with instead of the number of rows. */
    countFailure: BridgeException? = null,
    private val line: AnswerLine? = null,
) {
    private val paging =
        FakeListPaging(
            rows,
            wrap,
            { size -> BridgeAlbumsListCount(size.toULong(), size.toULong(), extra(size)) },
            deliverImmediately,
            windowFailure,
            countFailure,
            line,
        )
    var rows by paging::rows
    var deliverImmediately by paging::deliverImmediately
    var windowFailure by paging::pageFailure
    var countFailure by paging::countFailure

    val views = mutableListOf<FakeListViewSubscription>()
    val pages get() = paging.pages
    val counts get() = paging.counts
    val firstPage get() = paging.firstPage
    val firstCount get() = paging.firstCount

    /** The first view the handle opened, once it has. */
    val firstView = CompletableDeferred<FakeListViewSubscription>()

    /** The position of the row whose id is [id], null once the list has no such row. */
    fun positionOf(id: String): Int? = rows.indexOfFirst { idOf(it) == id }.takeIf { it >= 0 }

    /** The id of the row at [position], where a window placed there starts. */
    fun idAt(position: Int): String? = rows.getOrNull(position)?.let(idOf)

    /** The window's rows as the list stands: [limit] of them from the first whose id is not before [from]. */
    fun value(
        from: String?,
        limit: Int,
    ): BridgeAlbumsListView {
        val start =
            from?.let { id ->
                // A row that is still there keeps the window at it; one that went leaves it at the first row after its id.
                rows.indexOfFirst { idOf(it) == id }.takeIf { it >= 0 }
                    ?: rows.indexOfFirst { idOf(it) >= id }.let { if (it < 0) rows.size else it }
            } ?: 0
        val stop = minOf(start + limit, rows.size)
        return BridgeAlbumsListView(
            start.toULong(),
            wrap(if (start < stop) rows.subList(start, stop) else emptyList()),
            emptyList(),
            emptyList(),
            0L,
        )
    }

    /** Deliver the list as it stands to every count, view and page open, the count first. */
    fun changed() {
        paging.emitCount()
        views.toList().forEach { it.deliver() }
        paging.emitPages()
    }

    /** Deliver the count alone, as a write that adds or removes a row does beside the view. */
    fun emitCount() = paging.emitCount()

    fun openView(rows: BridgeRowsOnScreen): FakeListViewSubscription =
        FakeListViewSubscription(this, rows.first.toInt()..rows.last.toInt(), line).also {
            views += it
            firstView.complete(it)
            if (deliverImmediately) it.deliver()
        }

    fun openPage(
        offset: ULong,
        limit: ULong,
    ): AlbumsListPageSubscription {
        val read = paging.openPage(offset, limit)
        return object : AlbumsListPageSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()
        }
    }

    fun openCount(): AlbumsListCountSubscription {
        val read = paging.openCount()
        return object : AlbumsListCountSubscription(NoHandle) {
            override suspend fun next() = read.next()

            override suspend fun cancel() = read.cancel()
        }
    }
}

internal class FakeListViewSubscription(
    private val list: FakeList<*>,
    shown: IntRange,
    line: AnswerLine?,
) : AlbumsListViewSubscription(NoHandle) {
    private val events = PullChannel<BridgeAlbumsListView>(line)

    /** Each range of rows on screen the handle reported, starting with the one it opened with. */
    val reported = mutableListOf(shown)

    /** The rows on screen, which move with the row the screen keeps. */
    private val onScreen = FakeRowsOnScreen(shown)

    /** The id of the window's first row; null at the list's top. */
    private var from: String? = null
    private var limit = 0
    var cancelled = false
        private set

    /** Completes when the handle cancels the subscription. */
    val cancelledSignal = CompletableDeferred<Unit>()

    init {
        place()
    }

    override fun setVisible(rows: BridgeRowsOnScreen) {
        reported += rows.first.toInt()..rows.last.toInt()
        onScreen.report(rows, list::idAt)
        place()
        deliver()
    }

    override suspend fun next(): BridgeAlbumsListView = events.next()

    override suspend fun cancel() {
        cancelled = true
        events.cancel()
        cancelledSignal.complete(Unit)
    }

    /** Place the window around the rows on screen. */
    private fun place() {
        val window = fakeWindow(onScreen.positions, list.rows.size)
        from = if (window.start == 0) null else list.idAt(window.start)
        limit = window.limit
    }

    fun deliver() {
        val failure = list.windowFailure
        if (failure != null) {
            events.fail(failure)
            return
        }
        val movedBy = onScreen.follow(list::positionOf)
        if (movedBy != 0) place()
        events.deliver(list.value(from, limit).copy(topRowMovedBy = movedBy.toLong()))
    }

    /** Deliver [value] as it is, whatever the list holds. */
    fun deliver(value: BridgeAlbumsListView) {
        events.deliver(value)
    }
}

/**
 * A list's current rows, their open pages, and their counts. A test changes the rows and calls [changed] to deliver
 * the new page and count values in the shape each bridge list uses.
 */
internal class FakeListPaging<Row, Page, Count>(
    var rows: List<Row>,
    private val pageValue: (List<Row>) -> Page,
    private val countValue: (Int) -> Count,
    var deliverImmediately: Boolean = true,
    var pageFailure: BridgeException? = null,
    var countFailure: BridgeException? = null,
    private val line: AnswerLine? = null,
) {
    val pages = mutableListOf<FakeListPage<Page>>()
    val counts = mutableListOf<FakeListRead<Count>>()
    val firstPage = CompletableDeferred<FakeListPage<Page>>()
    val firstCount = CompletableDeferred<FakeListRead<Count>>()

    fun openPage(
        offset: ULong,
        limit: ULong,
    ): FakeListPage<Page> {
        val start = offset.toInt()
        val size = limit.toInt()
        return FakeListPage(
            places = start until start + size,
            value = { pageValue(rows.drop(start).take(size)) },
            failure = { pageFailure },
            line = line,
        ).also {
            pages += it
            firstPage.complete(it)
            if (deliverImmediately) it.deliver()
        }
    }

    fun openCount(): FakeListRead<Count> =
        FakeListRead(value = { countValue(rows.size) }, failure = { countFailure }, line = line).also {
            counts += it
            firstCount.complete(it)
            if (deliverImmediately) it.deliver()
        }

    fun emitCount() = counts.toList().forEach { it.deliver() }

    fun emitPages() = pages.toList().forEach { it.deliver() }

    fun changed() {
        emitCount()
        emitPages()
    }
}

/** A read that a test delivers from the list's current state. */
internal open class FakeListRead<Value>(
    private val value: () -> Value,
    private val failure: () -> BridgeException?,
    line: AnswerLine? = null,
) : HoldsPulls {
    private val pulls = PullChannel<Value>(line)
    val cancelled get() = pulls.cancelled
    val cancelledSignal = CompletableDeferred<Unit>()

    suspend fun next() = pulls.next()

    fun cancel() {
        pulls.cancel()
        cancelledSignal.complete(Unit)
    }

    fun deliver() {
        val error = failure()
        if (error == null) pulls.deliver(value()) else pulls.fail(error)
    }

    /** Deliver [value] as it is, whatever the list holds. */
    fun deliver(value: Value) = pulls.deliver(value)
}

internal class FakeListPage<Value>(
    val places: IntRange,
    value: () -> Value,
    failure: () -> BridgeException?,
    line: AnswerLine? = null,
) : FakeListRead<Value>(value, failure, line)

/** The album grid as the bridge lists it, over [albums] in the order of their ids. */
internal class FakeAlbumList(
    albums: List<BridgeAlbum> = emptyList(),
    deliverImmediately: Boolean = true,
    windowFailure: BridgeException? = null,
    /** Whether the grid groups its albums by artist, so that its cards show no artist line of their own. */
    grouped: Boolean = false,
    /** Whether the count answers without what the grid's count always carries, which core never does. */
    countWithoutGrid: Boolean = false,
    line: AnswerLine? = null,
) : FakeList<BridgeAlbum>(
        albums,
        idOf = { it.id },
        wrap = { held ->
            BridgeAlbumsListRows.Albums(
                held.map {
                    BridgeAlbumAppearance(
                        album = it,
                        displayArtistLine = it.artistLine.takeUnless { grouped },
                        primaryReleaseUnplayable = false,
                    )
                },
            )
        },
        extra = {
            if (countWithoutGrid) {
                BridgeAlbumsListCountExtra.None
            } else {
                BridgeAlbumsListCountExtra.AlbumGrid(it > 0, grouped = grouped, everyCardShowsArtistLine = !grouped)
            }
        },
        deliverImmediately = deliverImmediately,
        windowFailure = windowFailure,
        line = line,
    ) {
    var albums: List<BridgeAlbum>
        get() = rows
        set(value) {
            rows = value
        }
}

/** The composer list as the bridge lists it, over [composers] in the order a test gives them. */
internal class FakeComposerList(
    line: AnswerLine?,
    composers: List<BridgeComposerSummary> = emptyList(),
) : FakeList<BridgeComposerSummary>(
        composers,
        idOf = { it.personId },
        wrap = { BridgeAlbumsListRows.Composers(it) },
        line = line,
    )
