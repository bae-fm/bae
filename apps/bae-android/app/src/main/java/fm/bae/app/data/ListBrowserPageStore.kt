package fm.bae.app.data

import android.content.Context
import androidx.annotation.StringRes
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.runtime.structuralEqualityPolicy
import fm.bae.app.BaeLogger
import fm.bae.app.ErrorDisplays
import fm.bae.app.R
import fm.bae.screensubscription.ScreenSubscription
import kotlinx.coroutines.CoroutineScope
import uniffi.bae_bridge.BridgeListCountExtra
import uniffi.bae_bridge_albums.BridgeAlbumsListCountExtra
import uniffi.bae_bridge_albums.BridgeLibraryBrowseSection
import uniffi.bae_bridge_shared.BridgeException
import uniffi.bae_bridge_shared.BridgeRowsOnScreen
import uniffi.bae_bridge_transfers.BridgeTransfersListCountExtra

private val logger = BaeLogger("bae.ListBrowserPageStore")

/**
 * One library list read through an [OpenList]: its view and its count, and its headings as a read of their own.
 * The screen reports the rows it shows, and core keeps the window it reads around them. A failed read replaces the
 * list's rows with the failure until every read answers with a value again. When the list's parameters change, such
 * as its sort, the page keeps drawing the reads it has until the new parameters' reads answer or fail.
 */
abstract class ListBrowserPageStore<Parameter, Row>(
    private val appContext: Context,
    /** Core's answer to whether a failed read is worth reading again. */
    private val errors: ErrorDisplays,
    private val scope: CoroutineScope,
    /** The headline for a failed read, naming what this list holds. */
    @StringRes private val loadFailed: Int = R.string.library_load_failed,
) : BrowserPageState {
    private val pages = ListReadSwitch<PageReads> { it.stop() }
    private val shown: PageReads? get() = pages.shown

    /**
     * How many rows the screen fits, from its height and its row height; the list opens its view with that many
     * rows on screen, before any row arrives.
     */
    var screenRows = 1

    /** How many rows the list's count last said it has; 0 until it answers and after it fails. */
    val totalCount: Int
        get() =
            shown
                ?.list
                ?.count
                ?.answer
                ?.rows
                ?.toInt() ?: 0

    /** How far the list on screen has moved its top row; null while there is no list. */
    val topRowMovedBy: TopRowMovedBy? get() = shown?.list?.topRowMovedBy

    /** How many positions a screen lays out, as [OpenList.positionCount] says. */
    val positionCount: Int by derivedStateOf { shown?.list?.positionCount ?: 0 }

    /**
     * [positionCount] once the list's count has answered, and null until then. It reads the positions before the count
     * too: a derived value that starts to read the list's rows as the count answers runs a lazy list's content again,
     * though the content's number of items stays the same.
     */
    val countedPositions: Int? by derivedStateOf {
        shown?.list?.let { list -> list.positionCount.takeIf { list.count.answer != null } }
    }

    /**
     * Where the view's latest answer ends a person's page's preview of the person's works, as [ListViewDelivery.shown]
     * says; null until the view answers. Only the store of a person's works reads it.
     */
    val worksShown: Int? by derivedStateOf {
        shown?.list?.view?.answer?.let {
            checkNotNull(it.shown) { "a delivery of a person's works says how many rows the page shows" }
        }
    }

    private val onScreen = ReportedRows { pages.current?.list }

    /**
     * A failed read, else the list's count once it answers, else waiting for it. It changes only when what it says
     * changes, so a view's answer, which it reads for failures, runs no composable that reads it.
     */
    override val state: ListPageState by derivedStateOf(structuralEqualityPolicy()) {
        val reads = shown
        val failure = reads?.failure
        val count = reads?.list?.count?.answer
        when {
            reads == null -> ListPageState.Waiting
            failure != null -> failedFor(failure)
            count == null -> ListPageState.Waiting
            else -> ListPageState.Listed(isEmpty = count.rows.toInt() == 0)
        }
    }

    private var lastFailed: Pair<BridgeException, ListPageState.Failed>? = null

    /**
     * The page state for [failure], the same instance while the same failure stands, since a [PageError] compares by
     * instance.
     */
    private fun failedFor(failure: BridgeException): ListPageState.Failed {
        lastFailed?.let { (known, state) -> if (known === failure) return state }
        val state = ListPageState.Failed(PageError(appContext.getString(loadFailed), failure, errors, ::retry))
        lastFailed = failure to state
        return state
    }

    /** What the list's count carries besides the number of rows, such as History's choice of whose plays. */
    val countExtra: BridgeListCountExtra?
        get() = (shown?.list?.count?.answer as? LibraryListCount.Library)?.count?.extra

    /** What a transfers list's count carries besides the number of rows; null for any other list. */
    val transfersCountExtra: BridgeTransfersListCountExtra?
        get() = (shown?.list?.count?.answer as? LibraryListCount.Transfers)?.count?.extra

    /** Whether the album grid's count says the grid groups its rows by artist; other lists never do. */
    val grouped: Boolean
        get() {
            val count = shown?.list?.count?.answer as? LibraryListCount.Albums
            return (count?.count?.extra as? BridgeAlbumsListCountExtra.AlbumGrid)?.grouped == true
        }

    /** The artist headings of the album grid grouped by artist; none until they answer and after they fail. */
    val sections: List<BridgeLibraryBrowseSection> get() = shown?.sections?.answer.orEmpty()

    /** The row at [index], or null when the view's window doesn't hold it. */
    fun rowAt(index: Int): Row? = shown?.list?.rowAt(index)

    /** The artist in whose group of the album grid the row at [index] is, as the view named it with the row. */
    fun sectionAt(index: Int): String? = shown?.list?.sectionAt(index)

    fun activate(parameter: Parameter) {
        val running = pages.current
        if (running?.let { it.parameter == parameter } == true) return
        // The rows a stopped list kept answer only the parameters it read.
        if (running == null && pages.shown?.parameter != parameter) pages.close()
        start(parameter)
    }

    private fun start(parameter: Parameter) {
        val reads = PageReads(parameter, open(parameter))
        pages.open(reads)
        reads.start(0, maxOf(screenRows, 1) - 1)
        onScreen.tell()
    }

    /** Stops the list's reads and keeps its rows, which it shows when it reads the same parameters again. */
    fun deactivate() {
        onScreen.forget()
        pages.stopReading()
    }

    /** Stops the list's reads and forgets its rows. */
    fun end() {
        onScreen.forget()
        pages.close()
    }

    /** The screen shows the rows [rows] now, drawn from the value [drawn]; null for a list that keeps no top row. */
    fun reportRowsOnScreen(
        rows: BridgeRowsOnScreen,
        drawn: TopRowMovedBy? = null,
    ) = onScreen.report(rows, drawn)

    fun retry() {
        pages.current?.let { start(it.parameter) }
    }

    protected abstract fun open(parameter: Parameter): ListReads<Row>

    private fun settled(reads: PageReads) {
        pages.answered(reads, reads.settled)
    }

    /** One set of parameters' reads: the list's view and count, and the album grid's headings when it has them. */
    private inner class PageReads(
        val parameter: Parameter,
        private val reads: ListReads<Row>,
    ) {
        val list = OpenList(scope, reads, { settled(this) }, ::failed)

        /** The latest answer of the album grid's artist headings, a read of their own; null for a list without them. */
        var sections by mutableStateOf<LiveQueryState<List<BridgeLibraryBrowseSection>>?>(null)
            private set
        private var sectionDeliveries: ScreenSubscription<List<BridgeLibraryBrowseSection>>? = null

        /** The failure of a read whose latest answer is one, while one stands. */
        val failure: BridgeException? get() = list.failure ?: (sections as? LiveQueryState.Failed)?.error

        /** Whether every read has answered, with a value or a failure. */
        val settled: Boolean
            get() = failure != null || (list.answered && sections !is LiveQueryState.Waiting)

        fun start(
            first: Int,
            last: Int,
        ) {
            sectionDeliveries =
                reads.sections?.let { open ->
                    sections = LiveQueryState.Waiting
                    ScreenSubscription(
                        open(),
                        scope,
                        onValue = {
                            if (sections?.answer != it) sections = LiveQueryState.Answered(it)
                            settled(this)
                        },
                        onError = {
                            sections = LiveQueryState.Failed(it)
                            failed(it)
                        },
                    )
                }
            list.start(first, last)
        }

        fun stop() {
            list.stop()
            sectionDeliveries?.stop()
            sectionDeliveries = null
        }

        private fun failed(value: BridgeException) {
            logger.error("browser page query failed", value)
            settled(this)
        }
    }
}
