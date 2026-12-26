import BaeKitServices
import SwiftUI

/// The built rows of a scroll view and where each stands in it, so that the
/// scroll view can keep its top row in place, and the lists marked
/// `keptList` that it shows rows of. A lazy stack keeps the place by itself
/// only when a change adds rows above and removes none, and a list that reads
/// a window of its rows removes some as others arrive.
@MainActor
@Observable
final class KeptRows {
    private struct Row {
        var frame: CGRect
        /// Scroll `position` to the row, by the identity its `ForEach` gives
        /// it.
        let scroll:
            (_ position: inout ScrollPosition, _ anchor: UnitPoint) -> Void
    }

    private struct ShownList {
        weak var list: (any TopRowKeeping)?
        /// Whether the stack of its rows ends at a limit.
        let cut: Bool
        /// The revision of the list's rows; nil until it has delivered some.
        let revision: @MainActor () -> UInt64?
    }

    /// Rows stand elsewhere on each frame of a scroll, and no view draws from
    /// where they stand.
    @ObservationIgnored
    private var rows: [AnyHashable: Row] = [:]
    /// The scroll view's height.
    @ObservationIgnored
    var viewport: CGFloat = 0
    /// Whether the scroll view is at its top.
    @ObservationIgnored
    var atTop = true
    private var shownLists: [ObjectIdentifier: ShownList] = [:]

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

    func place<ID: Hashable & Sendable>(_ id: ID, at frame: CGRect) {
        rows[id] = Row(frame: frame) { position, anchor in
            position.scrollTo(id: id, anchor: anchor)
        }
    }

    func remove(_ id: some Hashable) {
        rows[id] = nil
    }

    /// How to scroll so that the rows on screen stay where they are now, or
    /// nil at the top of a list that `staysAtTop`, so that rows that come above
    /// the first one show. The first row that starts on screen is the one put
    /// back, so the row above it ends where it did even as its height changes,
    /// as when a row that arrives takes its day's heading. Of two that start
    /// together, the one of less height is kept: a mark of no height stays
    /// where it is as another row takes the place under it.
    func keepingTopRow(staysAtTop: Bool) -> (
        (inout ScrollPosition) -> Void
    )? {
        guard !(staysAtTop && atTop),
            let top = rows.values
                .filter({ $0.frame.minY >= 0 && $0.frame.minY < viewport })
                .min(by: {
                    ($0.frame.minY, $0.frame.height)
                        < ($1.frame.minY, $1.frame.height)
                })
        else { return nil }
        // `scrollTo` lines up the point `anchor.y` of the row with the point
        // `anchor.y` of the view, so the row's top lands at `anchor.y` times
        // the difference of their heights.
        let free = viewport - top.frame.height
        let anchor = UnitPoint(x: 0, y: free == 0 ? 0 : top.frame.minY / free)
        return { top.scroll(&$0, anchor) }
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

    /// Keep the scroll view's top row in place, also at the scroll view's top,
    /// as rows come or go above it in the lists it shows, each marked
    /// `keptList`.
    public func keepsTopRowOfLists() -> some View {
        keepsTopRow(staysAtTop: false, reading: { nil }, revision: { 0 })
    }

    /// Mark the stack of `list`'s rows (`KeptListRows`) in a scroll view that
    /// `keepsTopRowOfLists`, with the `limit` of those rows. A stack cut at a
    /// limit shows the list's first rows, so its list is not told to follow
    /// the top row, which would read rows past the limit and none it shows.
    public func keptList<Item>(_ list: PaginatedList<Item>, limit: Int? = nil)
        -> some View
    where Item.ID: Sendable {
        modifier(KeptList(list: list, cut: limit != nil))
    }

    /// Mark a row that a scroll view can keep in place. `id` is the identity
    /// the row's `ForEach` gives it.
    public func keptRow(id: some Hashable & Sendable) -> some View {
        modifier(KeptRow(id: id))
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

private struct KeptRow<ID: Hashable & Sendable>: ViewModifier {
    let id: ID

    @Environment(\.keptRows)
    private var rows

    /// Where the row last stood. A row under a pushed page disappears, and
    /// appears again where it was with no geometry change to report.
    @State
    private var frame: CGRect?

    func body(content: Content) -> some View {
        content
            .onGeometryChange(for: CGRect.self) {
                $0.frame(in: .scrollView)
            } action: {
                frame = $0
                rows?.place(id, at: $0)
            }
            .onAppear {
                if let frame {
                    rows?.place(id, at: frame)
                }
            }
            .onDisappear { rows?.remove(id) }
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
/// another list from its first row. Only this modifier reads the lists, the
/// revisions and the scroll position, so none of them redraws the view around
/// the scroll view.
private struct KeepsTopRow<Revision: Equatable>: ViewModifier {
    let staysAtTop: Bool
    let list: @MainActor () -> LoadEpoch?
    let reading: @MainActor () -> (any TopRowKeeping)?
    let revision: @MainActor () -> Revision

    @State
    private var rows = KeptRows()

    @State
    private var before = RowsBefore<
        RowsRevision<Revision>, (inout ScrollPosition) -> Void
    >()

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
        // body sees lays them out, and SwiftUI can report their new places
        // before it runs `onChange`, so the body takes the row to keep.
        before.take(shown) { rows.keepingTopRow(staysAtTop: staysAtTop) }
        return
            content
            .environment(\.keptRows, rows)
            .scrollPosition($position)
            .onGeometryChange(for: CGFloat.self) {
                $0.size.height
            } action: {
                rows.viewport = $0
            }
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
                // A scroll view at its top shows the new list from the first
                // row already. A position set for it would be applied again
                // when the scroll view returns from under a pushed page.
                if old.list != new.list {
                    if !rows.atTop { position.scrollTo(edge: .top) }
                }
                else if new.changedRows(since: old) {
                    before.kept?(&position)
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
