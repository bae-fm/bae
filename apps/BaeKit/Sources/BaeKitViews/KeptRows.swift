import BaeKit
import BaeKitServices
import SwiftUI
import os.log

private let logger = Logger.bae("KeptRows")

/// What a row is to the scroll view that keeps its top row in place.
struct KeptRowMark: Equatable {
    let id: AnyHashable
    /// The row's place in its list; nil for a row of no list that core reads.
    let place: Place?

    struct Place {
        let load: RowLoadID
        /// Where core has moved the row since it was drawn, or the last place
        /// the list lays out when that is above it; nil while the list lays
        /// out none. Once the row is gone, another has its place.
        let now: @MainActor () -> Int?

        /// The row's load identity where `now` says it is.
        @MainActor
        var current: RowLoadID? {
            now().map { RowLoadID(epoch: load.epoch, index: $0) }
        }
    }

    /// Whether the two mark one row, drawn at one place.
    static func == (mark: Self, other: Self) -> Bool {
        mark.id == other.id && mark.place?.load == other.place?.load
    }
}

/// The top row of a scroll view before its rows changed.
struct TopRow {
    private(set) var row: BuiltRows<KeptRowMark>.Row
    /// How far the last row that starts above this one is below the content's
    /// top; negative infinity when none is built.
    let rowAbove: CGFloat
    /// Where the built rows were.
    private let before: [AnyHashable: BuiltRows<KeptRowMark>.Row]

    init(
        _ row: BuiltRows<KeptRowMark>.Row,
        among rows: [BuiltRows<KeptRowMark>.Row]
    ) {
        self.row = row
        rowAbove =
            rows.map(\.fromStart).filter { $0 < row.fromStart }.max()
            ?? -.infinity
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

    /// Whether `row` moved in its list and its view did not, neither down nor
    /// along its line. The view of a row that left the screen stays where it
    /// was until SwiftUI's update ends, among the views of the rows that took
    /// its place. On an iPhone each row's view does, when SwiftUI updates as
    /// it lays out.
    func isLeftOver(_ row: BuiltRows<KeptRowMark>.Row) -> Bool {
        guard let old = before[row.mark.id] else { return false }
        return old.mark.place?.load != row.mark.place?.load
            && old.fromStart == row.fromStart
            && old.frame.minX == row.frame.minX
    }

    /// Whether `row` is this one, which SwiftUI has drawn at a new place in
    /// its list and moved there.
    func isRedrawnElsewhere(_ row: BuiltRows<KeptRowMark>.Row) -> Bool {
        row.mark.id == self.row.mark.id
            && row.mark.place?.load != self.row.mark.place?.load
            && !isLeftOver(row)
    }

    /// The rows among the built `rows` that say how far down this one now is,
    /// or nil when its list lays out no rows. The row says it itself when it is
    /// built, and else the rows of its list do, from the place core gives it.
    @MainActor
    func placed(among rows: [BuiltRows<KeptRowMark>.Row])
        -> [BuiltRows<KeptRowMark>.Placed]?
    {
        if let itself = rows.first(where: { $0.mark.id == row.mark.id }) {
            return [.init(itself, down: 0)]
        }
        guard let place = row.mark.place else { return [] }
        guard let now = place.now() else { return nil }
        return rows.compactMap { other in
            guard let load = other.mark.place?.load,
                load.epoch == place.load.epoch
            else { return nil }
            return .init(other, down: now - load.index)
        }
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
        /// The section whose first rows the stack shows; nil for a whole list.
        let section: AnyHashable?
        /// The revision of the list's rows; nil until it has delivered some.
        let revision: @MainActor () -> UInt64?
    }

    /// Where a top row was in the content when the lists were told of it.
    private struct ToldTop {
        /// How far below the content's top it starts.
        let start: CGFloat
        /// How far below the content's top the last row above it starts.
        let above: CGFloat
        /// The `layoutRevision` it was told in.
        let layout: Int
    }

    @ObservationIgnored
    let built = BuiltRows<KeptRowMark>(in: .scrollView)
    /// Whether the scroll view is at its top.
    @ObservationIgnored
    var atTop = true
    /// The top row that the lists were told last; nil when they were told of
    /// none.
    @ObservationIgnored
    private var told: ToldTop?
    /// The top row from the first change of an update until the update has
    /// ended, and how far the content's top was below the scroll view's once
    /// that change had put the row back.
    @ObservationIgnored
    private var updating: (top: TopRow, start: CGFloat)?
    /// The top row of `updating` where it now belongs: a step of the person's
    /// scroll can come before the update has ended.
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
    private var shownLists: [ObjectIdentifier: ShownList] = [:]
    /// The sections that the scroll view shows, which `keptSections` gives.
    @ObservationIgnored
    private var sections: Set<AnyHashable> = []

    init() {
        built.onJoin = { [weak self] scrollView in
            guard let self else { return }
            let beforeCommit = beforeCommit ?? BeforeCommit()
            self.beforeCommit = beforeCommit
            #if !canImport(AppKit)
                beforeCommit.join(scrollView)
            #endif
        }
    }

    /// The lists marked `keptList` in the scroll view that can follow its top
    /// row: those whose stack shows the whole list.
    var followingLists: [any TopRowKeeping] {
        shownLists.values.filter { $0.section == nil }.compactMap(\.list)
    }

    /// The revision of the rows of each list marked `keptList` that has
    /// delivered rows.
    var listRevisions: [ObjectIdentifier: UInt64] {
        shownLists.compactMapValues { $0.revision() }
    }

    func shows<Item>(_ list: PaginatedList<Item>, section: AnyHashable?)
    where Item.ID: Sendable {
        var shown = shownLists.filter { $0.value.list != nil }
        shown[ObjectIdentifier(list)] = ShownList(
            list: list,
            section: section
        ) { [weak list] in
            guard let list, list.delivered != nil else { return nil }
            return list.contentRevision
        }
        shownLists = shown
    }

    /// These rows, once they know that the scroll view shows `sections`.
    func showing(_ sections: Set<AnyHashable>) -> KeptRows {
        self.sections = sections
        return self
    }

    /// Whether the scroll view can have another row on top than the lists were
    /// told last. While its content stays as it was laid out, a scroll brings
    /// another on top once that row starts off screen, or the one above starts
    /// on screen.
    var mayHaveAnotherTop: Bool {
        guard let told, told.layout == built.layoutRevision,
            let scrollView = built.scrollView
        else { return true }
        let start = told.start + scrollView.startAsScrolled
        let above = told.above + scrollView.startAsScrolled
        return start < scrollView.topInset || start >= scrollView.bounds.height
            || above >= scrollView.topInset
    }

    /// Tell each of `lists` which row is on top and whether the scroll view
    /// keeps it, so that core follows that row. The scroll view keeps none at
    /// the top of a list that `staysAtTop`.
    func tell(
        _ lists: [any TopRowKeeping],
        staysAtTop: Bool,
        reading direction: LayoutDirection
    ) {
        // The rows are not yet where they belong. Once they are, `changes`
        // says so.
        guard updating == nil else { return }
        let top = topRow(staysAtTop: staysAtTop, reading: direction)
        told = top.map {
            ToldTop(
                start: $0.row.fromStart,
                above: $0.rowAbove,
                layout: built.layoutRevision
            )
        }
        for list in lists {
            list.showTop(
                top?.row.mark.place?.current,
                kept: !(staysAtTop && atTop)
            )
        }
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
        if let updatingTop { return updatingTop }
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
    /// frame that first shows the change. When its list no longer has it, the
    /// row that has its place shows there.
    func putBack(_ top: TopRow, reportingTo bugReports: BugReports?) {
        // Scrolled during SwiftUI's update, the scroll view shows no rows but
        // those around the top row, so its lists read no others. Once the
        // update has ended, no view is left over, and the top row's own says
        // where it is.
        _ = built.putBack(top.row) { rows in
            placed(top, among: rows.filter { !top.isLeftOver($0) })
        }
        guard let scrollView = built.scrollView else { return }
        updating = (top, scrollView.startAsScrolled)
        beforeCommit?
            .run { [weak self] in
                guard let self else { return }
                let top = updatingTop
                updating = nil
                guard let top else { return }
                putBack(settled: top, reportingTo: bugReports)
                built.changed()
            }
    }

    /// Show another list from its first row.
    func showFirstRow() {
        updating = nil
        beforeCommit?.cancel()
        // A scroll view at its top shows it already.
        if !atTop { built.scrollView?.scrollToTop() }
    }

    /// Put `top` back among rows of which no view is left over.
    private func putBack(
        settled top: TopRow,
        reportingTo bugReports: BugReports?
    ) {
        let outcome = built.putBack(top.row) { placed(top, among: $0) }
        switch outcome {
        case .inPlace: break
        case .notReached where top.row.mark.place != nil:
            logger.reportBug(
                operation: "keep a scroll view's top row in place",
                detail: AppBug(
                    "no row built is nearer to the top one",
                    localDetail: "the row \(top.row.mark.id)"
                ),
                to: bugReports
            )
        case .gone, .notReached:
            // The row's section left, or its list shows no rows. A row of no list
            // is in the scroll view or left it, as a section's heading does
            // with its section, and none of the others knows.
            logger.info(
                "The top row left: \(String(describing: top.row.mark.id))"
            )
        }
    }

    /// The rows among the built `rows` that say how far down `top` now is
    /// (`TopRow.placed`), or nil too once its section left the scroll view: the
    /// section's list then still has the rows it delivered last. The row's own
    /// view counts while the scroll view hides it, once SwiftUI has redrawn it
    /// elsewhere: SwiftUI can move the view to its new place and show it only
    /// once its update has ended, which nothing tells of, and another view can
    /// ask for a layout before then.
    private func placed(
        _ top: TopRow,
        among rows: [BuiltRows<KeptRowMark>.Row]
    ) -> [BuiltRows<KeptRowMark>.Placed]? {
        if let list = top.row.mark.place?.load.epoch.instance,
            let section = shownLists[list]?.section,
            !sections.contains(section)
        {
            return nil
        }
        return top.placed(
            among: rows + built.hiddenRows.filter(top.isRedrawnElsewhere)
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
    /// gives, is told which row the scroll view keeps on top.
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

    /// Mark the stack or grid of `list`'s rows in a scroll view that keeps its
    /// top row. One that shows the first rows alone, up to a limit, names the
    /// `section` of the page (`keptSections`) that they are. Its list is not
    /// told of the top row to follow it, which would read rows past the limit
    /// and none it shows.
    public func keptList<Item>(
        _ list: PaginatedList<Item>,
        section: AnyHashable? = nil
    ) -> some View where Item.ID: Sendable {
        modifier(KeptList(list: list, section: section))
    }

    /// Say which `sections` the scroll view around this content shows, which
    /// have a `keptList` each. A row on top whose section is no longer among
    /// them left with it.
    public func keptSections(_ sections: [AnyHashable]) -> some View {
        modifier(KeptSections(sections: Set(sections)))
    }

    /// Mark a row of no list that core reads, which a scroll view can keep in
    /// place. No other row of the scroll view has the same `id`.
    public func keptRow(id: some Hashable & Sendable) -> some View {
        modifier(KeptRow(mark: KeptRowMark(id: id, place: nil)))
    }

    /// Mark the row at `place` of `list`, which a scroll view can keep in
    /// place. The view read the place with the list's `topRowMovedBy`,
    /// `movedSince`. `laidOut` gives how many places the list lays out now,
    /// from its first.
    public func keptRow<Item>(
        _ place: ListPlace<Item>,
        movedSince: Int,
        of list: some TopRowKeeping,
        laidOut: @escaping @MainActor () -> Int
    ) -> some View {
        let drawn = DrawnListPlace(
            row: place.load.index,
            movedSince: movedSince
        )
        return modifier(
            KeptRow(
                mark: KeptRowMark(
                    id: place.id,
                    place: .init(load: place.load) {
                        let end = laidOut()
                        guard end > 0 else { return nil }
                        return min(
                            drawn.row(movedBy: list.topRowMovedBy),
                            end - 1
                        )
                    }
                )
            )
        )
    }
}

private struct KeptList<Item: Identifiable & Sendable & Equatable>: ViewModifier
where Item.ID: Sendable {
    let list: PaginatedList<Item>
    let section: AnyHashable?

    @Environment(\.keptRows)
    private var rows

    func body(content: Content) -> some View {
        content
            .onAppear { rows?.shows(list, section: section) }
            .onChange(of: ObjectIdentifier(list)) {
                rows?.shows(list, section: section)
            }
    }
}

private struct KeptSections: ViewModifier {
    let sections: Set<AnyHashable>

    @Environment(\.keptRows)
    private var rows

    func body(content: Content) -> some View {
        // Told as the body runs, before the change that takes a section away
        // has the scroll view put its top row back. SwiftUI runs the body for
        // the environment it gives, and runs none that returns the content as
        // it is.
        content.environment(\.keptRows, rows?.showing(sections))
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
            .task(id: Set(readLists.map { ObjectIdentifier($0) })) {
                for await _ in rows.built.changes() where rows.mayHaveAnotherTop
                {
                    tellLists()
                }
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

    private func tellLists() {
        rows.tell(
            readLists,
            staysAtTop: staysAtTop,
            reading: layoutDirection
        )
    }
}
