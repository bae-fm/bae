import BaeKit
import BaeKitServices
import SwiftUI
import os.log

private let logger = Logger.bae("KeptRows")

/// What a row is to the scroll view that keeps its top row in place.
struct KeptRowMark {
    let id: AnyHashable
    /// The row's place in its list; nil for a row of no list that core reads.
    let place: Place?

    struct Place {
        let list: LoadEpoch
        let index: Int
        /// The place of the row with an id in the list, nil for a row it
        /// doesn't have.
        let find: (AnyHashable) -> Int?
    }

    /// How many rows further down its list than this row the row `id` is, 0
    /// for this row, or nil when this row doesn't know.
    func rowsDown(to id: AnyHashable) -> Int? {
        if id == self.id { return 0 }
        guard let place, let found = place.find(id) else { return nil }
        return found - place.index
    }
}

/// The top row of a scroll view before its rows changed, and where the built
/// rows then were.
struct TopRow {
    private(set) var row: BuiltRows<KeptRowMark>.Row
    private let before: [AnyHashable: BuiltRows<KeptRowMark>.Row]

    init(
        _ row: BuiltRows<KeptRowMark>.Row,
        among rows: [BuiltRows<KeptRowMark>.Row]
    ) {
        self.row = row
        before = Dictionary(
            rows.map { ($0.mark.id, $0) },
            uniquingKeysWith: { first, _ in first }
        )
    }

    /// The row where a scroll that moved the content down by `distance` took
    /// it.
    func moved(down distance: CGFloat) -> TopRow {
        var top = self
        top.row = row.moved(down: distance)
        return top
    }

    /// Whether `row` moved in its list and its view did not. On a Mac, the
    /// view of a row that left the screen stays where it was until SwiftUI's
    /// update ends, among the views of the rows that took its place.
    func isLeftOver(_ row: BuiltRows<KeptRowMark>.Row) -> Bool {
        guard let old = before[row.mark.id] else { return false }
        return old.mark.place?.index != row.mark.place?.index
            && old.fromStart == row.fromStart
    }
}

/// The built rows of a scroll view that keeps its top row in place, and the
/// lists marked `keptList` that it shows rows of. A lazy stack keeps the place
/// by itself only when a change adds rows above and removes none, and a list
/// that reads a window of its rows removes some as others arrive.
@MainActor
@Observable
final class KeptRows {
    private struct ShownList {
        weak var list: (any TopRowKeeping)?
        /// Whether the stack of its rows ends at a limit.
        let cut: Bool
        /// The revision of the list's rows; nil until it has delivered some.
        let revision: @MainActor () -> UInt64?
    }

    @ObservationIgnored
    let built = BuiltRows<KeptRowMark>(in: .scrollView)
    /// Whether the scroll view is at its top.
    @ObservationIgnored
    var atTop = true
    #if canImport(AppKit)
        /// The top row from the first change of an update until the update has
        /// ended, and how far the content's top was below the scroll view's
        /// once that change had put the row back.
        @ObservationIgnored
        private var updating: (top: TopRow, start: CGFloat)?
        /// The top row of `updating` where it now belongs: a step of the
        /// person's scroll can come before the update has ended.
        private var updatingTop: TopRow? {
            guard let updating, let scrollView = built.scrollView else {
                return nil
            }
            return updating.top.moved(
                down: scrollView.startAsScrolled - updating.start
            )
        }
        /// Runs since the scroll view has rows.
        @ObservationIgnored
        private var beforeCommit: BeforeCommit?
    #endif
    private var shownLists: [ObjectIdentifier: ShownList] = [:]

    init() {
        #if canImport(AppKit)
            built.onJoin = { [weak self] _ in
                guard let self, beforeCommit == nil else { return }
                beforeCommit = BeforeCommit()
            }
        #endif
    }

    /// The lists marked `keptList` in the scroll view that can follow its top
    /// row: those whose stack no limit cuts.
    var followingLists: [any TopRowKeeping] {
        shownLists.values.filter { !$0.cut }.compactMap(\.list)
    }

    /// The revision of the rows of each list marked `keptList` that has
    /// delivered rows.
    var listRevisions: [ObjectIdentifier: UInt64] {
        shownLists.compactMapValues { $0.revision() }
    }

    func shows<Item>(_ list: PaginatedList<Item>, cut: Bool)
    where Item.ID: Sendable {
        var shown = shownLists.filter { $0.value.list != nil }
        shown[ObjectIdentifier(list)] = ShownList(list: list, cut: cut) {
            [weak list] in
            guard let list, list.delivered != nil else { return nil }
            return list.contentRevision
        }
        shownLists = shown
    }

    /// The row to put back once a change has laid out, or nil at the top of a
    /// list that `staysAtTop`, so that rows that come above the first one
    /// show. The first row that starts on screen is the one put back, so the
    /// row above it ends where it did even as its height changes, as when a
    /// row that arrives takes its day's heading. Of those that start together,
    /// a mark of no height is kept, since it stays where it is as another row
    /// takes the place under it, and else the first in reading order, as among
    /// the tiles of a grid's line.
    func topRow(
        staysAtTop: Bool,
        reading direction: LayoutDirection
    ) -> TopRow? {
        // A row's frame counts x from the left in each direction.
        func comesFirst(_ frame: CGRect, _ other: CGRect) -> Bool {
            if frame.minY != other.minY { return frame.minY < other.minY }
            if (frame.height == 0) != (other.height == 0) {
                return frame.height == 0
            }
            return direction == .rightToLeft
                ? frame.maxX > other.maxX : frame.minX < other.minX
        }
        #if canImport(AppKit)
            if let updatingTop { return updatingTop }
        #endif
        guard !(staysAtTop && atTop), let scrollView = built.scrollView else {
            return nil
        }
        let rows = built.rows
        return
            rows.filter {
                $0.frame.minY >= scrollView.topInset
                    && $0.frame.minY < scrollView.bounds.height
            }
            .min { comesFirst($0.frame, $1.frame) }
            .map { TopRow($0, among: rows) }
    }

    /// Scroll so that `top` is where it was before the rows changed, in the
    /// frame that first shows the change. When the list no longer has it, the
    /// scroll view keeps its offset.
    func putBack(_ top: TopRow, reportingTo bugReports: BugReports?) {
        #if canImport(AppKit)
            // Scrolled during SwiftUI's update, the scroll view shows no rows
            // but those around the top row, so its lists read no others. Once
            // the update has ended, no view is left over, and the top row's
            // own says where it is.
            _ = putBackNow(top)
            guard let scrollView = built.scrollView else { return }
            updating = (top, scrollView.startAsScrolled)
            beforeCommit?
                .run { [weak self] in
                    guard let self else { return }
                    let top = updatingTop
                    updating = nil
                    guard let top else { return }
                    report(putBackNow(top), of: top, to: bugReports)
                }
        #else
            // UIKit lays out SwiftUI's views as Core Animation commits them,
            // so nothing runs between the update's end and the commit.
            report(putBackNow(top), of: top, to: bugReports)
        #endif
    }

    /// Show another list from its first row.
    func showFirstRow() {
        #if canImport(AppKit)
            updating = nil
            beforeCommit?.cancel()
        #endif
        // A scroll view at its top shows it already.
        if !atTop { built.scrollView?.scrollToTop() }
    }

    private func putBackNow(_ top: TopRow) -> BuiltRows<KeptRowMark>.Outcome {
        let id = top.row.mark.id
        let list = top.row.mark.place?.list
        return built.putBack(top.row) { rows in
            var placed: [BuiltRows<KeptRowMark>.Placed] = []
            for row in rows where !top.isLeftOver(row) {
                if let down = row.mark.rowsDown(to: id) {
                    placed.append(.init(row, down: down))
                }
                else if let list, row.mark.place?.list == list {
                    // The list no longer has the top row.
                    return nil
                }
            }
            return placed
        }
    }

    private func report(
        _ outcome: BuiltRows<KeptRowMark>.Outcome,
        of top: TopRow,
        to bugReports: BugReports?
    ) {
        guard case .notReached = outcome else { return }
        logger.reportBug(
            operation: "keep a scroll view's top row in place",
            detail: AppBug(
                "no row built is nearer to the top one",
                localDetail: "the row \(top.row.mark.id)"
            ),
            to: bugReports
        )
    }
}

extension EnvironmentValues {
    @Entry
    fileprivate var keptRows: KeptRows?
}

extension View {
    /// Keep the scroll view's top row in place as rows come or go above it:
    /// each time `revision` changes, the `keptRow`s on screen stay where they
    /// are. When another `list` takes the place of the one the rows are of,
    /// its rows show from the first one. A scroll view that `staysAtTop`
    /// stays there while it is at its top. A scroll view that starts at
    /// `offset` has no `scrollTargetLayout`, with which SwiftUI leaves the top
    /// inset out of the offset. The list that reads the rows, which `reading`
    /// gives, is told whether the scroll view keeps its top row.
    public func keepsTopRow<Revision: Equatable>(
        from offset: Double? = nil,
        staysAtTop: Bool = true,
        list: @escaping @MainActor () -> LoadEpoch? = { nil },
        reading: @escaping @MainActor () -> (any TopRowKeeping)?,
        revision: @escaping @MainActor () -> Revision
    ) -> some View {
        modifier(
            KeepsTopRow(
                offset: offset,
                staysAtTop: staysAtTop,
                list: list,
                reading: reading,
                revision: revision
            )
        )
    }

    /// Keep the scroll view's top row in place as rows come or go above it in
    /// the lists it shows, each marked `keptList`: also at the scroll view's
    /// top, unless it `staysAtTop`, which shows the rows that come above the
    /// first one.
    public func keepsTopRowOfLists(staysAtTop: Bool = false) -> some View {
        keepsTopRow(staysAtTop: staysAtTop, reading: { nil }, revision: { 0 })
    }

    /// Mark the stack or grid of `list`'s rows in a scroll view that
    /// `keepsTopRowOfLists`, `cut` when those rows have a limit. A cut stack
    /// shows the list's first rows, so its list is not told to follow the top
    /// row, which would read rows past the limit and none it shows.
    public func keptList<Item>(_ list: PaginatedList<Item>, cut: Bool = false)
        -> some View
    where Item.ID: Sendable {
        modifier(KeptList(list: list, cut: cut))
    }

    /// Mark a row of no list that core reads, which a scroll view can keep in
    /// place. No other row of the scroll view has the same `id`.
    public func keptRow(id: some Hashable & Sendable) -> some View {
        modifier(KeptRow(mark: KeptRowMark(id: id, place: nil)))
    }

    /// Mark the row at `place`, one of a list's `places`, which a scroll view
    /// can keep in place.
    public func keptRow<Item>(
        _ place: ListPlace<Item>,
        in places: ListPlaces<Item>
    ) -> some View {
        modifier(
            KeptRow(
                mark: KeptRowMark(
                    id: place.id,
                    place: .init(
                        list: place.load.epoch,
                        index: place.load.index
                    ) { id in
                        (id.base as? ListPlace<Item>.RowID)
                            .flatMap(places.position)
                    }
                )
            )
        )
    }
}

private struct KeptList<Item: Identifiable & Sendable & Equatable>: ViewModifier
where Item.ID: Sendable {
    let list: PaginatedList<Item>
    let cut: Bool

    @Environment(\.keptRows)
    private var rows

    func body(content: Content) -> some View {
        content
            .onAppear { rows?.shows(list, cut: cut) }
            .onChange(of: ObjectIdentifier(list)) {
                rows?.shows(list, cut: cut)
            }
    }
}

private struct KeptRow: ViewModifier {
    let mark: KeptRowMark

    @Environment(\.keptRows)
    private var rows

    func body(content: Content) -> some View {
        if let rows {
            content.builtRow(mark, in: rows.built)
                // SwiftUI lists the albums of a person's page to VoiceOver on
                // a Mac only while something observes each tile's geometry,
                // which it does not document.
                .onGeometryChange(for: Bool.self) { _ in
                    true
                } action: { _ in
                }
        }
        else {
            content
        }
    }
}

/// The list a scroll view's rows are of, the revision of those rows, and the
/// revision of the rows of each `keptList` that has delivered some.
private struct RowsRevision<Content: Equatable>: Equatable {
    let list: LoadEpoch?
    let content: Content
    let keptLists: [ObjectIdentifier: UInt64]

    /// Whether the rows the view showed as `old` changed. A list's first rows
    /// don't count: the lists of one scroll view load in any order.
    func changedRows(since old: Self) -> Bool {
        content != old.content
            || keptLists.contains { list, revision in
                old.keptLists[list].map { $0 != revision } ?? false
            }
    }
}

/// What a view takes of its rows before the change a body draws lays them out.
@MainActor
public final class RowsBefore<Revision: Equatable, Kept> {
    private var revision: Revision?
    public private(set) var kept: Kept?

    public init() {}

    /// Take `kept` once for each new `revision`.
    public func take(_ revision: Revision, kept: () -> Kept?) {
        guard revision != self.revision else { return }
        self.revision = revision
        self.kept = kept()
    }
}

/// Keeps the scroll view's `keptRow`s on screen where they are each time
/// `revision` changes, or the rows of one of its `keptList`s do, and shows
/// another list from its first row. Only this modifier reads the lists and
/// the revisions, so none of them redraws the view around the scroll view.
private struct KeepsTopRow<Revision: Equatable>: ViewModifier {
    let staysAtTop: Bool
    let list: @MainActor () -> LoadEpoch?
    let reading: @MainActor () -> (any TopRowKeeping)?
    let revision: @MainActor () -> Revision

    @State
    private var rows = KeptRows()

    @State
    private var before = RowsBefore<
        RowsRevision<Revision>, TopRow
    >()

    @Environment(\.layoutDirection)
    private var layoutDirection

    @Environment(BugReports.self)
    private var bugReports: BugReports?

    /// Where the scroll view starts.
    @State
    private var position: ScrollPosition

    init(
        offset: Double?,
        staysAtTop: Bool,
        list: @escaping @MainActor () -> LoadEpoch?,
        reading: @escaping @MainActor () -> (any TopRowKeeping)?,
        revision: @escaping @MainActor () -> Revision
    ) {
        self.staysAtTop = staysAtTop
        self.list = list
        self.reading = reading
        self.revision = revision
        _position = State(
            initialValue: offset.map { ScrollPosition(y: $0) }
                ?? ScrollPosition()
        )
    }

    func body(content: Content) -> some View {
        let shown = RowsRevision(
            list: list(),
            content: revision(),
            keptLists: rows.listRevisions
        )
        // The rows stand where the last layout put them until the change this
        // body sees lays them out.
        before.take(shown) {
            rows.topRow(
                staysAtTop: staysAtTop,
                reading: layoutDirection
            )
        }
        return
            content
            .environment(\.keptRows, rows)
            .scrollPosition($position)
            .onScrollGeometryChange(for: Bool.self) {
                $0.contentOffset.y + $0.contentInsets.top <= 0
            } action: {
                rows.atTop = $1
                tellLists()
            }
            .onChange(
                of: Set(readLists.map { ObjectIdentifier($0) }),
                initial: true
            ) {
                tellLists()
            }
            .onChange(of: shown) { old, new in
                if old.list != new.list {
                    rows.showFirstRow()
                }
                else if new.changedRows(since: old), let top = before.kept {
                    rows.putBack(top, reportingTo: bugReports)
                }
            }
    }

    /// The lists to tell about the top row: the one `reading` gives and the
    /// scroll view's `followingLists`.
    private var readLists: [any TopRowKeeping] {
        [reading()].compactMap(\.self) + rows.followingLists
    }

    /// Tell each of `readLists` whether the scroll view keeps its top row.
    private func tellLists() {
        for list in readLists {
            list.keepsTopRow = !(staysAtTop && rows.atTop)
        }
    }
}
