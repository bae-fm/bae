import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("PaginatedList")

// MARK: - PaginatedList

extension BridgeRowsOnScreen {
    /// The positions from the first row on screen to the last.
    public var positions: ClosedRange<Int> { Int(first)...Int(last) }
}

/// A list that a screen tells whether it keeps its top row on screen where it
/// is when rows come or go above it.
@MainActor
public protocol TopRowKeeping: AnyObject {
    var keepsTopRow: Bool { get set }
}

/// An ordered list of the rows its view delivers.
///
/// The list reads one view of its rows (`ListViewQuery`): core keeps one
/// live window of the list around the rows on screen, moves and sizes it, and
/// delivers its rows with the position of the first. The count of the whole
/// list and the artist headings of the album grid are reads of their own.
///
/// The rows on screen are the positions held by `holdPage(containing:)`,
/// `changeHolds(taking:releasing:)` and `withPage(containing:_:)`, and the
/// list reports them to core each time they change.
@MainActor
@Observable
public class PaginatedList<Row: Identifiable & Sendable & Equatable>:
    TopRowKeeping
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
            updateStackPositionCount()
            onCount()
        }
    }

    /// Whether the count answered that the list has no rows; false until it
    /// answers. A screen that shows only whether the list is empty reads
    /// this, so a count that changes and stays above zero, or a reopen that
    /// reads the count again, runs none of its body.
    public private(set) var isEmpty = false

    /// How many positions a stack that keeps its top row lays out: the
    /// count's, or through the last row delivered while that is past them.
    /// The count and the rows answer apart, in either order, so at its end
    /// such a stack would otherwise be too short for the row it keeps. A
    /// delivery that leaves it alone runs no body of the view that reads it.
    public private(set) var stackPositionCount = 0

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
    /// positions, the total, or the headings. A value that repeats what the
    /// list already holds leaves it alone. When this value changes, the viewport scrolls
    /// back to the row it showed, so the row on top stays on top when rows
    /// above it come or go.
    public private(set) var contentRevision: UInt64 = 0

    /// The first read after `loadInitial`, its first rows or its count,
    /// failed before both delivered. The grid that shows the list shows an
    /// error and Retry instead of the empty-library placeholder: a failed
    /// first read is not an empty library. A later failure keeps what is on
    /// screen and goes to `onError`, and so does each failure of a list that
    /// `loadReplacement` opened.
    public private(set) var initialLoadError: DisplayError?

    /// This list's `LoadEpoch`. A row puts it in its `RowLoadID` for
    /// `.task(id:)`, so the row's load restarts when a new list replaces this
    /// one.
    public var loadEpoch: LoadEpoch {
        LoadEpoch(instance: ObjectIdentifier(self))
    }

    /// Why a read of the list failed, while one has failed and has not
    /// answered since: the rows' failure first, then the count's, then the
    /// headings'.
    public var readError: DisplayError? { failures.first }
    /// Whether a read of the list failed and has not answered since.
    public var readFailed: Bool { readError != nil }
    private let failures = ReadFailures<ListRead>(logger: logger)

    /// The rows the view last delivered. Views read it while they draw, so
    /// Observation tracks it: a view that keeps the delivery as a value,
    /// such as a lazy grid's slots, draws again when the next one arrives.
    public private(set) var delivered: ListViewDelivery<Row>? {
        didSet { updateStackPositionCount() }
    }

    /// How many rows further down the list core has moved the row the screen
    /// keeps on top, summed over the deliveries. A table that keeps its rows
    /// itself scrolls by as much as the sum changed since it last drew, so it
    /// misses no move when two deliveries arrive before it draws. A screen
    /// that records a position with the sum it drew finds the row again as
    /// far down as the sum grew since.
    public private(set) var topRowMovedBy = 0

    @ObservationIgnored
    private let queries: BridgeListQueries<Row>
    @ObservationIgnored
    private let onError: (any Error) -> Void
    /// Runs as `count` changes, for an owner that publishes a value of its
    /// own from the count.
    @ObservationIgnored
    private let onCount: () -> Void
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
    /// The row from which the list reports the rows on screen, for a screen
    /// that holds rows above its top one too; nil for a screen whose first held
    /// row is on top, or that shows no row of the list.
    @ObservationIgnored
    private var topRow: NamedTopRow?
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
    private var reported: ReportedRows?
    /// The tasks waiting for a position's row, each under the position.
    @ObservationIgnored
    private let rowWaiting = Waiting()
    @ObservationIgnored
    private let firstAnswerWaiting = Waiting()
    /// The tasks waiting for every read of the list to answer.
    @ObservationIgnored
    private let answersWaiting = Waiting()
    /// The tasks waiting for every read of the list to answer with none
    /// failed.
    @ObservationIgnored
    private let replacementWaiting = Waiting()
    /// Whether the headings opened last have answered, with headings or a
    /// failure; true for a list without headings.
    @ObservationIgnored
    private var sectionsAnswered = true
    /// Whether the view opened last has delivered.
    @ObservationIgnored
    private var firstAnswered = false
    @ObservationIgnored
    private var cancelled = false
    /// What the list's first read is for, which says where a failed read
    /// goes.
    @ObservationIgnored
    private var firstRead = FirstRead.shown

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

    /// Whether the screen keeps its top row on screen where it is when rows
    /// come or go above it; false until the screen says so. The list reports
    /// it with the rows on screen, and core moves the window with that row.
    @ObservationIgnored
    public var keepsTopRow = false {
        didSet {
            guard keepsTopRow != oldValue else { return }
            report()
        }
    }

    /// Report the rows on screen from the row on top, `row`, and keep that
    /// row where it is (`keepsTopRow`) when `kept`. A nil `row` says that no
    /// row of the list is on screen, and the list reports the rows the screen
    /// holds.
    public func showTopRow(_ row: Int?, kept: Bool) {
        name(
            row.map { NamedTopRow(position: $0, isOnScreen: true) },
            kept: kept
        )
    }

    /// Keep `row` where it is (`keepsTopRow`) though the screen scrolled it off
    /// and shows other rows, none of which it draws from what core reads until
    /// it names a row on screen again. The list reports a screen of rows from
    /// `row`, so core's window stays around it.
    public func keepOffScreenRow(_ row: Int) {
        name(NamedTopRow(position: row, isOnScreen: false), kept: true)
    }

    private func name(_ row: NamedTopRow?, kept: Bool) {
        topRow = row
        if keepsTopRow == kept {
            report()
        }
        else {
            keepsTopRow = kept
        }
    }

    /// Where the row drawn at `place` is now.
    public func position(of place: DrawnListPlace) -> Int {
        place.row(movedBy: topRowMovedBy)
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
        onError: @escaping (any Error) -> Void,
        onCount: @escaping () -> Void = {}
    ) {
        self.queries = queries
        self.onError = onError
        self.onCount = onCount
    }

    /// Hold `position` as a row on screen for as long as the calling task
    /// runs: the list's view keeps the rows on screen loaded, with a screen
    /// of rows on each side. A row on screen holds its position from a
    /// `.task`, which SwiftUI cancels when the row leaves.
    public func holdPage(containing position: Int) async {
        precondition(position >= 0, "a list position is never negative")
        shown[position, default: 0] += 1
        lastHeld = position
        defer { release(position, from: \.shown) }
        // A row that left before its task ran is never on screen.
        if !Task.isCancelled { report() }
        await Task.untilCancelled()
    }

    /// Hold each position of `taken` as a row on screen and end one hold of
    /// each position of `released`, then report the rows on screen once. A
    /// screen that builds its rows together holds them here, so that no
    /// report names only some of them.
    public func changeHolds(
        taking taken: Set<Int>,
        releasing released: Set<Int>
    ) {
        precondition(
            taken.allSatisfy { $0 >= 0 },
            "a list position is never negative"
        )
        for position in taken { shown[position, default: 0] += 1 }
        if let last = taken.max() { lastHeld = last }
        for position in released { endHold(position, from: \.shown) }
        report()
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
        openView(at: reported?.rows.positions ?? visible)
    }

    /// End the list's reads. The list keeps what it drew, and `resume` reads
    /// it again.
    public func cancel() {
        cancelled = true
        dropView()
        countDeliveries?.stop()
        countDeliveries = nil
        sectionDeliveries?.stop()
        sectionDeliveries = nil
        resolveAllWaiters()
    }
}

extension PaginatedList {
    // MARK: - The view

    /// Open a new view of the list with `rows` on screen. The list keeps
    /// drawing the rows it has until the new view answers, so a reopen or
    /// another order never empties the screen while core reads the new
    /// window.
    private func openView(at rows: ClosedRange<Int>) {
        dropView()
        firstAnswered = false
        let shown = onScreen(rows)
        reported = ReportedRows(shown)
        guard let query = opened(.view, { try queries.view(shown) })
        else { return }
        let deliveries = ScreenSubscription(
            query.values,
            onValue: { [weak self] answer in self?.take(answer) },
            onError: { [weak self] error in self?.failed(.view, error) }
        )
        view = OpenView(
            query: query,
            deliveries: deliveries,
            dropped: query.opened()
        )
    }

    /// End the open view's reads.
    private func dropView() {
        view?.deliveries.stop()
        view?.dropped()
        view = nil
    }

    /// The rows on screen: the run of held positions around the kept row's
    /// position, while the screen holds it, because a lazy stack that scrolls
    /// to where core moved that row first builds rows where the row was.
    /// Else the longest run of held positions, and of two runs as long, the
    /// one around the position the screen held last. A screen holds its rows
    /// in one run. Its new rows start their holds one after another, so a row
    /// that starts before its neighbours is a run of one that must not name
    /// the screen, and the holds of rows it showed before a jump end soon
    /// after, so the new run is the longest by then.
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
        if let keptPosition = reported?.keptPosition,
            let run = runs.first(where: { $0.contains(keptPosition) })
        {
            return run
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

    /// The rows on screen: a screen from the last reveal that waits, else a
    /// screen or more from the row on top the screen named, else the
    /// rows the screen holds, at least a screen of them from the first, else
    /// a screen from where the view opened. A screen that starts to draw a
    /// list holds its rows one by one, and until it holds them all, the rows
    /// it holds are not all the rows it shows.
    private var visible: ClosedRange<Int> {
        if let reveal = reveals.keys.max() {
            return reveal...(reveal + screen - 1)
        }
        if let topRow {
            let first = topRow.position
            let end = first + screen - 1
            // Rows held from before a scroll are not around the new top row.
            guard topRow.isOnScreen, let held, held.contains(first)
            else { return first...end }
            return first...max(held.upperBound, end)
        }
        guard let held else { return opening...(opening + screen - 1) }
        return held
            .lowerBound...max(held.upperBound, held.lowerBound + screen - 1)
    }

    /// The rows at `positions` on screen as the list reports them. A reveal
    /// that waits keeps no row, since the screen scrolls away from it.
    private func onScreen(_ positions: ClosedRange<Int>) -> BridgeRowsOnScreen {
        BridgeRowsOnScreen(
            first: UInt64(positions.lowerBound),
            last: UInt64(positions.upperBound),
            keepsTopRow: keepsTopRow && reveals.isEmpty
        )
    }

    /// Tell the view the rows on screen when they changed since the list last
    /// told it.
    private func report() {
        guard let view else { return }
        let shown = onScreen(visible)
        guard shown != reported?.rows else { return }
        reported = ReportedRows(shown)
        view.query.setVisible(shown)
    }

    private func release(
        _ position: Int,
        from holds: ReferenceWritableKeyPath<PaginatedList, [Int: Int]>
    ) {
        endHold(position, from: holds)
        report()
    }

    private func endHold(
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
                self?.failures.answered(.count)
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
                failures.answered(.sections)
                if self.sections != sections {
                    self.sections = sections
                    contentRevision += 1
                }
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
        failures.answered(.view)
        reported?.keptPosition? += next.window.topRowMovedBy
        if let position = topRow?.position {
            topRow?.position = max(0, position + next.window.topRowMovedBy)
        }
        if next.window != delivered {
            delivered = next.window
            contentRevision += 1
        }
        if next.window.topRowMovedBy != 0 {
            topRowMovedBy += next.window.topRowMovedBy
        }
        next.taken()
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

    private func updateStackPositionCount() {
        let positions = max(positionCount, delivered?.end ?? 0)
        if positions != stackPositionCount { stackPositionCount = positions }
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
        start(.shown)
    }

    /// `loadInitial` for a list that replaces one the person still sees: wait
    /// until the rows, the count and any headings have answered, with no read
    /// failed and unanswered since. A read that fails before then goes to
    /// `onError` and sets no `initialLoadError`. A cancelled task or
    /// `cancel()` ends the wait.
    public func loadReplacement() async {
        guard !Task.isCancelled else { return }
        start(.replacement)
        await replacementWaiting.wait(unless: canReplace)
    }

    /// Open the list to take the place of `old`, the list on screen, reading
    /// the rows `old` shows. After an `old` whose first read succeeded, this
    /// returns as `loadReplacement` does, so a failed read leaves `old` on
    /// screen. With no `old`, or after one whose first read failed, it returns
    /// as `loadInitial` does, so a failed read shows in the list's place.
    public func load(replacing old: PaginatedList<Row>?) async {
        replace(old)
        if let old, old.initialLoadError == nil {
            await loadReplacement()
        }
        else {
            await loadInitial()
        }
    }

    private func start(_ read: FirstRead) {
        cancelled = false
        firstRead = read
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
        if firstAnswered && count != nil { firstRead = .answered }
        rowWaiting.release(where: isSatisfied)
        if firstAnswered || initialLoadError != nil {
            firstAnswerWaiting.releaseAll()
        }
        if hasAnswered {
            answersWaiting.releaseAll()
        }
        if canReplace {
            replacementWaiting.releaseAll()
        }
    }

    /// Whether every read the list opened last has answered: its first
    /// rows, its count and its headings, or the first read failed.
    private var hasAnswered: Bool {
        initialLoadError != nil
            || (firstAnswered && count != nil && sectionsAnswered)
    }

    /// Whether every read of the list has answered and none has a failure
    /// outstanding, so the list can take the place of another.
    private var canReplace: Bool {
        hasAnswered && readError == nil
    }

    private func resolveAllWaiters() {
        rowWaiting.releaseAll()
        firstAnswerWaiting.releaseAll()
        answersWaiting.releaseAll()
        replacementWaiting.releaseAll()
    }

    // MARK: - Failures

    private func failed(_ read: ListRead, _ error: any Error) {
        guard let failure = DisplayError(error) else { return }
        failures.fail(error, in: read)
        switch firstRead {
        case .shown:
            initialLoadError = failure
            rowWaiting.releaseAll()
            settled()
        case .replacement, .answered:
            onError(error)
        }
    }

    private func forgetFailedReads() {
        for read in ListRead.allCases {
            failures.answered(read)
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

extension PaginatedList {
    // MARK: - Test/Preview support

    #if DEBUG
        /// Seed the rows synchronously for shots and tests, with a count of
        /// `rows` that carries `extra`, the extra this list's count carries.
        public func preloadRows(
            rows: [Row],
            extra: LibraryListCount.Extra
        ) {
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

/// What a list's first read is for, until its first rows and count have both
/// delivered.
private enum FirstRead {
    /// The screen shows the list: a failed read is `initialLoadError`.
    case shown
    /// The list replaces one the person still sees: a failed read goes to
    /// `onError`.
    case replacement
    /// Both have delivered: the list keeps its rows, also through a `reopen`,
    /// and a failed read goes to `onError`.
    case answered
}

/// One of the list's live reads, in the order their failures show.
private enum ListRead: CaseIterable {
    case view
    case count
    case sections
}

/// The row a screen keeps on top, or names as its top one.
private struct NamedTopRow {
    var position: Int
    /// False for a row the screen keeps and has scrolled off.
    let isOnScreen: Bool
}

/// The rows on screen a list reported to its view.
private struct ReportedRows {
    let rows: BridgeRowsOnScreen
    /// Where the top row of the report is in the rows the list has, or nil
    /// when the report keeps no row. Each delivery moves it as far as core
    /// moved the row.
    var keptPosition: Int?

    init(_ rows: BridgeRowsOnScreen) {
        self.rows = rows
        keptPosition = rows.keepsTopRow ? Int(rows.first) : nil
    }
}

/// A list's open view: the query the list reports the rows on screen to,
/// and the subscription that delivers the query's rows.
@MainActor
private struct OpenView<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    let query: ListViewQuery<Row>
    let deliveries: ScreenSubscription<PulledValues<ListViewAnswer<Row>>>
    /// What runs as the list drops the view.
    let dropped: @MainActor @Sendable () -> Void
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

// MARK: - Row places

/// A position of a list in a view that keeps its top row in place. The row is
/// identified by the item there, so that the view can follow that item as
/// others come and go above it.
public struct ListPlace<Item: Hashable & Sendable>: Identifiable, Sendable {
    public enum RowID: Hashable, Sendable {
        case item(LoadEpoch, Item)
        /// A position whose row the list hasn't read.
        case unread(RowLoadID)
    }

    public let load: RowLoadID
    public let id: RowID
}

/// The places at `positions` of a list, where `item` names what stands at a
/// position whose row the list has read. `read` has the positions of those
/// rows, nil before the list has read any.
public struct ListPlaces<Item: Hashable & Sendable>: RandomAccessCollection {
    private let epoch: LoadEpoch
    private let positions: Range<Int>
    private let read: Range<Int>
    private let item: (Int) -> Item?

    public init(
        in epoch: LoadEpoch,
        positions: Range<Int>,
        read: Range<Int>?,
        item: @escaping (Int) -> Item?
    ) {
        self.epoch = epoch
        self.positions = positions
        self.read = read ?? 0..<0
        self.item = item
    }

    public var startIndex: Int { positions.lowerBound }
    public var endIndex: Int { positions.upperBound }

    public subscript(position: Int) -> ListPlace<Item> {
        let load = RowLoadID(epoch: epoch, index: position)
        return ListPlace(
            load: load,
            id: item(position).map { .item(epoch, $0) } ?? .unread(load)
        )
    }

    /// The position in the list of the row `id`, which may be outside these
    /// places, or nil when the list has not read it.
    public func position(of id: ListPlace<Item>.RowID) -> Int? {
        switch id {
        case .item: read.first { self[$0].id == id }
        case .unread(let load): self[load.index].id == id ? load.index : nil
        }
    }
}
