import BaeKitServices
import SwiftUI

/// The built rows of a lazy scroll view and where each stands in it, so that
/// the scroll view can keep its top row in place. A lazy stack keeps the place
/// by itself only when a change adds rows above and removes none, and a list
/// that reads a window of its rows removes some as others arrive.
@MainActor
final class KeptRows {
    private struct Row {
        var frame: CGRect
        /// Scroll `position` to the row, by the identity its `ForEach` gives
        /// it.
        let scroll:
            (_ position: inout ScrollPosition, _ anchor: UnitPoint) -> Void
    }

    private var rows: [AnyHashable: Row] = [:]
    /// The scroll view's height.
    var viewport: CGFloat = 0
    /// Whether the scroll view is at its top.
    var atTop = true

    func place<ID: Hashable & Sendable>(_ id: ID, at frame: CGRect) {
        rows[id] = Row(frame: frame) { position, anchor in
            position.scrollTo(id: id, anchor: anchor)
        }
    }

    func remove(_ id: some Hashable) {
        rows[id] = nil
    }

    /// Scroll so that the rows on screen stay where they are, or nowhere at
    /// the top of a list that `staysAtTop`, so that rows that come above the
    /// first one show. The first row that starts on screen is the one put
    /// back, so the row above it ends where it did even as its height changes,
    /// as when a row that arrives takes its day's heading.
    func keepTopRow(_ position: inout ScrollPosition, staysAtTop: Bool) {
        guard !(staysAtTop && atTop),
            let top = rows.values
                .filter({ $0.frame.minY >= 0 && $0.frame.minY < viewport })
                .min(by: { $0.frame.minY < $1.frame.minY })
        else { return }
        // `scrollTo` lines up the point `anchor.y` of the row with the point
        // `anchor.y` of the view, so the row's top lands at `anchor.y` times
        // the difference of their heights.
        let free = viewport - top.frame.height
        top.scroll(
            &position,
            UnitPoint(x: 0, y: free == 0 ? 0 : top.frame.minY / free)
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
        reading: @escaping @MainActor () -> (any TopRowKeeping)? = { nil },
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

    /// Mark a row that a scroll view can keep in place. `id` is the identity
    /// the row's `ForEach` gives it.
    public func keptRow(id: some Hashable & Sendable) -> some View {
        modifier(KeptRow(id: id))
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

/// The list a scroll view's rows are of, and the revision of those rows.
private struct RowsRevision<Content: Equatable>: Equatable {
    let list: LoadEpoch?
    // periphery:ignore - tells revisions apart: compared, never read.
    let content: Content
}

/// Keeps the scroll view's `keptRow`s on screen where they are each time
/// `revision` changes, and shows another list from its first row. Only this
/// modifier reads the lists, the revision and the scroll position, so none of
/// them redraws the view around the scroll view.
private struct KeepsTopRow<Revision: Equatable>: ViewModifier {
    let staysAtTop: Bool
    let list: @MainActor () -> LoadEpoch?
    let reading: @MainActor () -> (any TopRowKeeping)?
    let revision: @MainActor () -> Revision

    @State
    private var rows = KeptRows()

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
                tellList()
            }
            .onChange(
                of: reading().map(ObjectIdentifier.init),
                initial: true
            ) {
                tellList()
            }
            .onChange(of: RowsRevision(list: list(), content: revision())) {
                old,
                new in
                if old.list == new.list {
                    rows.keepTopRow(&position, staysAtTop: staysAtTop)
                }
                // A scroll view at its top shows the new list from the first
                // row already. A position set for it would be applied again
                // when the scroll view returns from under a pushed page.
                else if !rows.atTop {
                    position.scrollTo(edge: .top)
                }
            }
    }

    /// Tell the list that reads the rows whether the scroll view keeps its top
    /// row.
    private func tellList() {
        reading()?.keepsTopRow = !(staysAtTop && rows.atTop)
    }
}
