import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("PaginatedList")

// MARK: - PaginatedList

/// An ordered list of the rows its view delivers.
///
/// The list reads one view of its rows (`ListViewQuery`): core keeps one
/// live window of the list around the rows on screen, moves and sizes it, and
/// delivers its rows with the position of the first. The count of the whole
/// list and the artist headings of the album grid are reads of their own.
///
/// The rows on screen are the positions held by `holdPage(containing:)` and
/// `withPage(containing:_:)`, and the list reports them to core each time
/// they change.
@MainActor
@Observable
public final class PaginatedList<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    /// The list's count, from its last value: how many rows the list has,
    /// and what the count carries beside them, such as the album grid's album
    /// count or the Storage Manager's total size. `nil` until the count
    /// answers after `loadInitial` or `reopen` opened the list. The list
    /// never uses the number of rows its view holds as the count, so a
    /// screen decides whether to show an empty list only after the count's
    /// first value arrives.
    public private(set) var count: LibraryListCount? {
        didSet {
            let empty = count?.rows == 0
            if empty != isEmpty { isEmpty = empty }
        }
    }

    /// Whether the count answered that the list has no rows; false until it
    /// answers. A screen that shows only whether the list is empty reads
    /// this, so a count that changes and stays above zero, or a reopen that
    /// reads the count again, runs none of its body.
    public private(set) var isEmpty = false

    /// Whether this list can pass its running count and window to another
    /// view. A cancelled list can still display the last count it received.
    public var hasLiveCount: Bool {
        countDeliveries != nil && view != nil && count != nil
            && initialLoadError == nil
    }

    /// The artist headings of the album grid grouped by artist, from their own
    /// read.
    public private(set) var sections: [BridgeLibraryBrowseSection] = []

    /// Whether the list reads artist headings: the album grid grouped by
    /// artist.
    public var readsHeadings: Bool { queries.sections != nil }

    /// Advances when a delivery changes what the list holds: the rows at its
    /// positions, or the total. A value that repeats what the list already
    /// holds leaves it alone. When this value changes, the viewport scrolls
    /// back to the row it showed, so the row on top stays on top when rows
    /// above it come or go.
    public private(set) var contentRevision: UInt64 = 0

    /// The first read after `loadInitial`, its first rows or its count,
    /// failed before both delivered. The grid that shows the list shows an
    /// error and Retry instead of the empty-library placeholder: a failed
    /// first read is not an empty library. A later failure keeps what is on
    /// screen and goes to `onError`.
    public private(set) var initialLoadError: DisplayError?

    /// This list's `LoadEpoch`. A row puts it in its `RowLoadID` for
    /// `.task(id:)`, so the row's load restarts when a new list replaces this
    /// one.
    public var loadEpoch: LoadEpoch {
        LoadEpoch(instance: ObjectIdentifier(self))
    }

    /// Whether a read of the list failed and has not answered since.
    public var readFailed: Bool { !failedReads.isEmpty }
    private var failedReads: Set<ListRead> = []

    /// The rows the view last delivered. Views read it while they draw, so
    /// Observation tracks it: a view that keeps the delivery as a value,
    /// such as a lazy grid's slots, draws again when the next one arrives.
    public private(set) var delivered: ListViewDelivery<Row>?

    @ObservationIgnored
    private let queries: BridgeListQueries<Row>
    @ObservationIgnored
    private let onError: (any Error) -> Void
    /// The cards whose rows the view marks, and the rows it says they are.
    @ObservationIgnored
    fileprivate let cardMarks = ListCardMarks()
    /// The view the list opened last, which delivers its rows; nil once
    /// the list is cancelled.
    @ObservationIgnored
    private var view: OpenView<Row>?
    @ObservationIgnored
    private var countDeliveries:
        ScreenSubscription<PulledValues<LibraryListCount>>?
    @ObservationIgnored
    private var sectionDeliveries:
        ScreenSubscription<PulledValues<[BridgeLibraryBrowseSection]>>?
    /// How many holds of rows on screen each position has.
    @ObservationIgnored
    private var shown: [Int: Int] = [:]
    /// The position the screen held last, which names the run of held rows
    /// on screen when two runs are as long.
    @ObservationIgnored
    private var lastHeld: Int?
    /// How many reveals wait on each position: a reveal reads one row, which
    /// the screen then scrolls to.
    @ObservationIgnored
    private var reveals: [Int: Int] = [:]
    /// The position the list's view opened at, which the rows on screen
    /// start from until the screen holds rows of its own.
    @ObservationIgnored
    private var opening = 0
    /// The rows on screen the list last reported to its view.
    @ObservationIgnored
    private var reported: ClosedRange<Int>?
    /// The tasks waiting for a position's row, each under the position.
    @ObservationIgnored
    private let rowWaiting = Waiting()
    @ObservationIgnored
    private let firstAnswerWaiting = Waiting()
    /// The tasks waiting for every read of the list to answer.
    @ObservationIgnored
    private let answersWaiting = Waiting()
    /// Whether the headings opened last have answered, with headings or a
    /// failure; true for a list without headings.
    @ObservationIgnored
    private var sectionsAnswered = true
    /// Whether the view opened last has delivered.
    @ObservationIgnored
    private var firstAnswered = false
    @ObservationIgnored
    private var cancelled = false
    /// Whether the first rows and the count have both delivered since
    /// `loadInitial` last opened the list. Until they have, a failed read is
    /// the first read's failure; after, the list keeps its rows, also through
    /// a `reopen`, and sends the failure to `onError`.
    @ObservationIgnored
    private var firstReadAnswered = false

    /// How many rows the screen fits; nil until the screen measures itself
    /// with `fit`. The list opens its view with that many rows on screen,
    /// and reports them before the screen holds any row.
    @ObservationIgnored
    public private(set) var screenRows: Int? {
        didSet {
            guard screenRows != oldValue else { return }
            report()
        }
    }

    /// Size the list's window to a screen `height` tall whose rows are
    /// `rowHeight` tall, `columns` to a row: the rows the screen shows whole,
    /// and one more row for the rows its edges cut. A screen not laid out
    /// yet, with no height or no row height, sets nothing.
    public func fit(height: CGFloat, rowHeight: CGFloat, columns: Int = 1) {
        guard height > 0, rowHeight > 0, columns > 0 else { return }
        screenRows = (Int(ceil(height / rowHeight)) + 1) * columns
    }

    /// Open with the screen size of `old`, the list this one replaces, so the
    /// first rows this list reads cover the rows on screen, and the screen
    /// can swap to it with no placeholder rows. Call it before `loadInitial`.
    public func replace(_ old: PaginatedList<Row>?) {
        guard let rows = old?.screenRows else { return }
        screenRows = rows
    }

    public init(
        queries: BridgeListQueries<Row>,
        onError: @escaping (any Error) -> Void
    ) {
        self.queries = queries
        self.onError = onError
    }

    /// Hold `position` as a row on screen for as long as the calling task
    /// runs: the list's view keeps the rows on screen loaded, with a screen
    /// of rows on each side. A row on screen holds its position from a
    /// `.task`, which SwiftUI cancels when the row leaves. `loaded` runs
    /// once the view has delivered the row, or the count shows the list ends
    /// before it.
    public func holdPage(
        containing position: Int,
        loaded: @MainActor () -> Void = {}
    ) async {
        precondition(position >= 0, "a list position is never negative")
        shown[position, default: 0] += 1
        lastHeld = position
        defer { release(position, from: \.shown) }
        await waitForRow(at: position)
        if !Task.isCancelled { loaded() }
        await Task.untilCancelled()
    }

    /// Read the row at `position` and keep it while `body` runs, for a
    /// reveal that scrolls to it or a read of the row. Until `body` returns,
    /// the list reports a screen of rows from `position` as the rows on
    /// screen, since the screen scrolls there. `body` starts once the view
    /// has delivered the row at the position, or once the count shows the
    /// list ends before it, so the row is there to read, and stays there
    /// until `body` returns.
    ///
    /// A task that is cancelled before the view delivers the row stops
    /// waiting, so `body` runs without the row.
    public func withPage<T>(
        containing position: Int,
        _ body: @MainActor () async throws -> T
    ) async rethrows -> T {
        precondition(position >= 0, "a list position is never negative")
        reveals[position, default: 0] += 1
        defer { release(position, from: \.reveals) }
        await waitForRow(at: position)
        return try await body()
    }

    /// Report the rows on screen, and wait until the view has delivered the
    /// row at `position` or the count shows the list ends before it.
    private func waitForRow(at position: Int) async {
        guard !Task.isCancelled, !cancelled else { return }
        report()
        await rowWaiting.wait(key: position, unless: isSatisfied(position))
    }

    /// Read a cancelled list again, at the rows it last reported. It keeps
    /// drawing the rows, count and headings it had until the new reads
    /// answer. A list that reads already, or one that was never cancelled,
    /// stays as it is.
    public func resume() {
        guard cancelled else { return }
        cancelled = false
        forgetFailedReads()
        guard initialLoadError == nil else {
            startInitialLoad()
            return
        }
        openCount()
        openSections()
        openView(at: reported ?? visible)
    }

    /// End the list's reads. The list keeps what it drew, and `resume` reads
    /// it again.
    public func cancel() {
        cancelled = true
        view?.deliveries.stop()
        view = nil
        countDeliveries?.stop()
        countDeliveries = nil
        sectionDeliveries?.stop()
        sectionDeliveries = nil
        resolveAllWaiters()
    }

    // MARK: - The view

    /// Open a new view of the list with `rows` on screen. The list keeps
    /// drawing the rows it has until the new view answers, so a reopen or
    /// another order never empties the screen while core reads the new
    /// window.
    private func openView(at rows: ClosedRange<Int>) {
        view?.deliveries.stop()
        view = nil
        firstAnswered = false
        reported = rows
        guard
            let query = opened(
                .view,
                {
                    try queries.view(
                        UInt64(rows.lowerBound),
                        UInt64(rows.upperBound)
                    )
                }
            )
        else { return }
        view = OpenView(
            query: query,
            deliveries: ScreenSubscription(
                query.values,
                onValue: { [weak self] answer in self?.take(answer) },
                onError: { [weak self] error in self?.failed(.view, error) }
            )
        )
        if !cardMarks.asked.isEmpty {
            query.setDetailCards?(cardMarks.asked)
        }
    }

    /// The rows on screen: the longest run of held positions, and of two
    /// runs as long, the one around the position the screen held last. A
    /// screen holds its rows in one run. Its new rows start their holds one
    /// after another, so a row that starts before its neighbours is a run of
    /// one that must not name the screen, and the holds of rows it showed
    /// before a jump end soon after, so the new run is the longest by then.
    private var held: ClosedRange<Int>? {
        let latest = lastHeld.flatMap { shown[$0] == nil ? nil : $0 }
        guard let seed = latest ?? shown.keys.max() else { return nil }
        var runs: [ClosedRange<Int>] = []
        for position in shown.keys.sorted() {
            if let last = runs.last, last.upperBound + 1 == position {
                runs[runs.count - 1] = last.lowerBound...position
            }
            else {
                runs.append(position...position)
            }
        }
        return runs.max {
            ($0.count, $0.contains(seed) ? 1 : 0)
                < ($1.count, $1.contains(seed) ? 1 : 0)
        }
    }

    /// How many rows the screen shows: as many as it fits, else as many as
    /// it holds, else one.
    private var screen: Int {
        max(1, screenRows ?? held?.count ?? 1)
    }

    /// The rows on screen: a screen from the last reveal that waits, else the
    /// rows the screen holds, at least a screen of them from the first, else
    /// a screen from where the view opened. A screen that starts to draw a
    /// list holds its rows one by one, and until it holds them all, the rows
    /// it holds are not all the rows it shows.
    private var visible: ClosedRange<Int> {
        if let reveal = reveals.keys.max() {
            return reveal...(reveal + screen - 1)
        }
        guard let held else { return opening...(opening + screen - 1) }
        return held
            .lowerBound...max(held.upperBound, held.lowerBound + screen - 1)
    }

    /// Tell the view the rows on screen when they changed since the list last
    /// told it.
    private func report() {
        guard let view, visible != reported else { return }
        reported = visible
        view.query.setVisible(
            UInt64(visible.lowerBound),
            UInt64(visible.upperBound)
        )
    }

    private func release(
        _ position: Int,
        from holds: ReferenceWritableKeyPath<PaginatedList, [Int: Int]>
    ) {
        guard let count = self[keyPath: holds][position] else {
            preconditionFailure("released a hold never taken")
        }
        if count > 1 {
            self[keyPath: holds][position] = count - 1
        }
        else {
            self[keyPath: holds].removeValue(forKey: position)
            report()
        }
    }
}

extension PaginatedList {
    // MARK: - The reads beside the view

    private func openCount() {
        countDeliveries?.stop()
        guard let query = opened(.count, { try queries.count() }) else {
            return
        }
        countDeliveries = ScreenSubscription(
            query,
            onValue: { [weak self] count in
                self?.answered(.count)
                self?.apply(count)
            },
            onError: { [weak self] error in self?.failed(.count, error) }
        )
    }

    private func openSections() {
        guard let makeSections = queries.sections else { return }
        sectionDeliveries?.stop()
        sectionsAnswered = false
        sectionDeliveries = ScreenSubscription(
            makeSections(),
            onValue: { [weak self] sections in
                guard let self else { return }
                answered(.sections)
                if self.sections != sections { self.sections = sections }
                sectionsAnswered = true
                settled()
            },
            onError: { [weak self] error in
                guard let self else { return }
                sectionsAnswered = true
                failed(.sections, error)
                settled()
            }
        )
    }

    private func apply(_ next: LibraryListCount) {
        if next.rows != count?.rows {
            contentRevision += 1
        }
        if next != count {
            count = next
        }
        settled()
    }
}

extension PaginatedList {
    // MARK: - The view's deliveries

    fileprivate func take(_ next: ListViewAnswer<Row>) {
        firstAnswered = true
        answered(.view)
        if next.window != delivered {
            delivered = next.window
            contentRevision += 1
        }
        cardMarks.take(next.detailRows)
        settled()
    }
}

extension PaginatedList {
    // MARK: - What the count says

    /// How many positions a screen lays out: the count's rows once the count
    /// answers, and none before.
    public var positionCount: Int {
        count.map { Int($0.rows) } ?? 0
    }

    /// How many distinct items the list's rows show, as its count says;
    /// `nil` until the count has answered.
    public var itemCount: Int? {
        count.map { Int($0.items) }
    }

    /// Whether the library holds a track to shuffle, as the album grid's
    /// count says; `nil` until it has answered, and for a list that is not
    /// the album grid.
    public var canShuffle: Bool? {
        guard case .albumGrid(let canShuffle, _, _)? = count?.albumExtra else {
            return nil
        }
        return canShuffle
    }
}

extension PaginatedList {
    // MARK: - Loading

    /// Read the list's count and its view at the rows on screen, or at its
    /// top, and wait for the view's first rows; the view draws the count when
    /// it answers. The owner calls this when it opens the list, and again to
    /// retry a failed first read.
    public func loadInitial() async {
        guard !Task.isCancelled else { return }
        startInitialLoad()
        await waitForFirstRows()
    }

    /// Start the count and row reads, including on Retry. The owner stops
    /// both with `cancel()` when the list leaves the screen.
    public func startInitialLoad() {
        cancelled = false
        firstReadAnswered = false
        opening = 0
        openReads(at: visible)
    }

    /// Read the list again with its view opened at `position` until the
    /// screen reports the rows it shows there, and wait for the view's first
    /// rows, not the count. The list drops the view, count and headings it
    /// read before and opens new reads, so every value it receives comes from
    /// after the write that made the reopen necessary. It keeps drawing the
    /// rows it had until the new view answers.
    public func reopen(at position: Int) async {
        opening = position
        openReads(at: position...(position + screen - 1))
        await waitForFirstRows()
    }

    private func openReads(at rows: ClosedRange<Int>) {
        if initialLoadError != nil { initialLoadError = nil }
        forgetFailedReads()
        // The count read before is not this read's: the list holds none until
        // the new one answers.
        count = nil
        contentRevision += 1
        openCount()
        openSections()
        openView(at: rows)
    }

    private func waitForFirstRows() async {
        await firstAnswerWaiting.wait(
            unless: firstAnswered || initialLoadError != nil
        )
    }
}

extension PaginatedList {
    // MARK: - Waiting

    /// Whether the current view has delivered the row at `position`, or the
    /// count shows the list ends before it. A row the list keeps drawing
    /// while it waits for a new view's first rows is not the current view's.
    private func isSatisfied(_ position: Int) -> Bool {
        if firstAnswered, row(at: position) != nil { return true }
        guard let count else { return false }
        return position >= Int(count.rows)
    }

    /// The view or the count delivered: resume every task whose row is now
    /// there or past the list's end.
    private func settled() {
        firstReadAnswered = firstReadAnswered || (firstAnswered && count != nil)
        rowWaiting.release(where: isSatisfied)
        if firstAnswered || initialLoadError != nil {
            firstAnswerWaiting.releaseAll()
        }
        if hasAnswered {
            answersWaiting.releaseAll()
        }
    }

    /// Whether every read the list opened last has answered: its first
    /// rows, its count and its headings, or the first read failed.
    private var hasAnswered: Bool {
        initialLoadError != nil
            || (firstAnswered && count != nil && sectionsAnswered)
    }

    private func resolveAllWaiters() {
        rowWaiting.releaseAll()
        firstAnswerWaiting.releaseAll()
        answersWaiting.releaseAll()
    }

    // MARK: - Failures

    private func failed(_ read: ListRead, _ error: any Error) {
        guard let failure = DisplayError(error) else { return }
        logger.error("Live list read failed: \(String(reflecting: error))")
        failedReads.insert(read)
        if !firstReadAnswered {
            initialLoadError = failure
            rowWaiting.releaseAll()
            settled()
            return
        }
        onError(error)
    }

    /// `read` answered, so a failure it had is over.
    private func answered(_ read: ListRead) {
        if failedReads.contains(read) {
            failedReads.remove(read)
        }
    }

    private func forgetFailedReads() {
        if !failedReads.isEmpty {
            failedReads = []
        }
    }
}

extension PaginatedList {
    // MARK: - Waiting for the count and where the list opened

    /// Wait until the list's count has answered, or the first read failed.
    public func waitForCount() async {
        // The count settles the wait for a row past any the list holds.
        await rowWaiting.wait(
            key: Int.max,
            unless: count != nil || initialLoadError != nil
        )
    }

    /// Wait until every read the list opened last has answered: its first
    /// rows, its count and, for the album grid grouped by artist, its artist
    /// headings; or until a read failed.
    public func waitForAnswers() async {
        await answersWaiting.wait(unless: hasAnswered)
    }

    /// The position of the first row on screen: the top of the rows the
    /// screen holds, of the last reveal that waits, or of where the view
    /// opened.
    public var topPosition: Int {
        visible.lowerBound
    }

    /// What `open` returns, or nil after reporting its failure: a list over
    /// a request core refuses opens no read.
    private func opened<T>(_ read: ListRead, _ open: () throws -> T) -> T? {
        do {
            return try open()
        }
        catch {
            failed(read, error)
            return nil
        }
    }
}

extension PaginatedList {
    /// Whether every card of the album grid shows an artist line, as the
    /// flat grid's do, which the count says; false until the count answers,
    /// and for the grid grouped by artist, whose sections say which cards do.
    public var everyCardShowsArtistLine: Bool {
        guard case .albumGrid(_, _, let everyCard)? = count?.albumExtra else {
            return false
        }
        return everyCard
    }
}

extension PaginatedList where Row == BridgeAlbumAppearance {
    /// Mark the rows of `cards` in each answer of the view: the cards whose
    /// details the album grid shows.
    public func setDetailCards(_ cards: [BridgeAlbumCard]) {
        guard cardMarks.ask(cards) else { return }
        view?.query.setDetailCards?(cards)
    }

    /// Which row of `delivered` the view's last answer says `card` is, nil
    /// when the answer doesn't name the card. Observation tracks each card's
    /// mark apart.
    public func detailRow(of card: BridgeAlbumCard) -> BridgeAlbumDetailRow? {
        cardMarks.row(of: card)
    }
}

extension PaginatedList {
    // MARK: - Test/Preview support

    #if DEBUG
        /// Seed the rows synchronously for shots and tests, with a count of
        /// `rows` that carries `extra`, the extra this list's count carries.
        public func preloadRows(rows: [Row], extra: LibraryListCount.Extra) {
            delivered = ListViewDelivery(start: 0, rows: rows)
            firstAnswered = true
            count = LibraryListCount(
                rows: UInt64(rows.count),
                items: UInt64(rows.count),
                extra: extra
            )
        }
    #endif
}

// MARK: - Queries

extension PaginatedList {
    /// Returns the ID at `position`.
    public func idAt(_ position: Int) -> Row.ID? {
        row(at: position)?.id
    }

    /// The row the list holds at `position`, or nil if the view's window
    /// doesn't hold it.
    public func row(at position: Int) -> Row? {
        delivered?.row(at: position)
    }

    /// Every held position with the id held there, in position order.
    public var loadedEntries: [(position: Int, id: Row.ID)] {
        guard let delivered else { return [] }
        return delivered.rows.enumerated()
            .map {
                (position: delivered.start + $0, id: $1.id)
            }
    }
}

/// One of the list's live reads.
private enum ListRead {
    case view
    case count
    case sections
}

/// A list's open view: the query the list reports the rows on screen to,
/// and the subscription that delivers the query's rows.
@MainActor
private struct OpenView<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    let query: ListViewQuery<Row>
    let deliveries: ScreenSubscription<PulledValues<ListViewAnswer<Row>>>
}

// MARK: - Row load identity

// periphery:ignore
/// Identity a view folds into its row `.task(id:)` so swapping the list for a
/// new sort or filter restarts each visible row's load.
public struct LoadEpoch: Hashable, Sendable {
    public let instance: ObjectIdentifier

    public init(instance: ObjectIdentifier) {
        self.instance = instance
    }
}

// periphery:ignore
/// A row's load-task identity: which list epoch and which row position. Every
/// paginated consumer keys its per-row `.task(id:)` on this, so a row's load
/// restarts when its position changes or when the list is swapped.
public struct RowLoadID: Hashable, Sendable {
    public let epoch: LoadEpoch
    public let index: Int

    public init(epoch: LoadEpoch, index: Int) {
        self.epoch = epoch
        self.index = index
    }
}
