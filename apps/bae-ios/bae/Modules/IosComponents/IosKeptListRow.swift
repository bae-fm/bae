import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import SwiftUI
import UIKit
import os.log

private let logger = Logger.bae("IosKeptListRow")

/// What a row is to a `List` that keeps its top row in place
/// (`keepsTopListRow`).
public enum IosKeptListRow {
    /// A row above those of the list that core reads for the screen.
    case aboveList
    /// A row of that list.
    case ofList
    /// A place in that list whose row the app has not read. The `List` keeps
    /// the first row it has read instead.
    case unread
}

/// The rows a `List` shows: a `revision` that changes when they do, and the
/// `list` that core reads for some of them.
public struct IosShownListRows<Revision: Equatable>: Equatable {
    let list: LoadEpoch?
    let revision: Revision

    public init(list: LoadEpoch?, revision: Revision) {
        self.list = list
        self.revision = revision
    }
}

extension View {
    /// Keep the top row of a `List` where it is on screen as rows come or go
    /// above it, each time the `shown` rows change. When the change takes the top
    /// row, the next one that stays is kept. The `List` stays at its top while
    /// it is there, and stays at its offset when another `list` takes the place
    /// of the one the rows are of. `place` gives a `keptListRow`'s place among
    /// the rows as they are now, or nil once it is gone.
    ///
    /// `keep` hears whether the list that core reads keeps its top row: while
    /// it `follows` and the top row is one of its own.
    public func keepsTopListRow<ID: Hashable, Revision: Equatable>(
        _ rows: IosKeptListRows<ID>,
        shown: @escaping @MainActor () -> IosShownListRows<Revision>,
        follows: @escaping @MainActor () -> Bool,
        keep: @escaping @MainActor (Bool) -> Void,
        place: @escaping @MainActor (ID) -> Int?
    ) -> some View {
        modifier(
            KeepsTopListRow(
                rows: rows,
                shown: shown,
                follows: follows,
                keep: keep,
                place: place
            )
        )
    }

    /// Mark a row that the `List` of `rows` can keep in place.
    public func keptListRow<ID: Hashable>(
        id: ID,
        _ kind: IosKeptListRow,
        in rows: IosKeptListRows<ID>
    ) -> some View {
        background { KeptListRowAnchor(id: id, kind: kind, rows: rows) }
    }
}

/// The built rows of a `List` that keeps its top row (`keepsTopListRow`), and
/// the scroll view they are in.
///
/// A `List` scrolls to a row at its top, middle or bottom alone and takes no
/// `ScrollPosition`, so the rows' own scroll view does the scrolling, through
/// UIKit's public API. SwiftUI documents no such view: this relies on a `List`
/// being a `UIScrollView` with the view behind each built row inside it. Where
/// that is not so, a bug report says it, and the `List` works but keeps no row.
@MainActor
public final class IosKeptListRows<ID: Hashable> {
    /// A row on screen.
    fileprivate struct Row {
        let id: ID
        let kind: IosKeptListRow
        /// How far below the top of the `List` the row starts.
        let top: CGFloat
        let height: CGFloat
    }

    private weak var scroll: UIScrollView?
    private let views = NSHashTable<KeptListRowAnchor<ID>.RowView>.weakObjects()
    /// Whether a row in no scroll view was reported, which each of them would
    /// be.
    private var reportedNoScroll = false

    public init() {}

    fileprivate func add(
        _ view: KeptListRowAnchor<ID>.RowView,
        reportingTo bugReports: BugReports
    ) {
        guard let scroll = view.scrollViewAncestor else {
            if !reportedNoScroll {
                reportedNoScroll = true
                logger.reportBug(
                    operation: "find the scroll view of a list's rows",
                    detail: "the row \(view.id) is in no scroll view",
                    to: bugReports
                )
            }
            return
        }
        self.scroll = scroll
        views.add(view)
    }

    fileprivate var atTop: Bool {
        guard let scroll else { return true }
        return scroll.contentOffset.y <= -scroll.adjustedContentInset.top
    }

    /// The rows on screen, the top one first.
    private var onScreen: [Row] {
        guard let scroll else { return [] }
        return views.allObjects
            .compactMap { view in
                guard view.isShown(in: scroll) else { return nil }
                let frame = view.convert(view.bounds, to: scroll)
                guard frame.intersects(scroll.bounds) else { return nil }
                return Row(
                    id: view.id,
                    kind: view.kind,
                    top: frame.minY - scroll.bounds.minY,
                    height: frame.height
                )
            }
            .sorted { $0.top < $1.top }
    }

    /// The rows that start on screen, the top one first.
    fileprivate var startingOnScreen: [Row] {
        onScreen.filter { $0.top >= 0 }
    }

    /// Lay out the rows as they are now, and scroll until the first of `rows`
    /// that still has a place is as far below the top as it was.
    fileprivate func putBack(
        _ rows: [Row],
        place: (ID) -> Int?,
        reportingTo bugReports: BugReports
    ) {
        guard let scroll,
            let kept = rows.first(where: { place($0.id) != nil }),
            let target = place(kept.id)
        else { return }
        layOutRows(in: scroll)
        // The `List` builds the rows on screen alone and estimates the heights of
        // the rest, so a row that moved far is reached through the rows that
        // each scroll builds nearer to it.
        var distance = Int.max
        while true {
            let shown = onScreen
            if let now = shown.first(where: { $0.id == kept.id }) {
                scrollBy(now.top - kept.top)
                return
            }
            let nearest =
                shown
                .compactMap { row in place(row.id).map { (row: row, off: target - $0) } }
                .min { abs($0.off) < abs($1.off) }
            guard let nearest, abs(nearest.off) < distance else {
                logger.reportBug(
                    operation: "keep a list's top row in place",
                    detail: "no row on screen is nearer to the one at place \(target)",
                    to: bugReports
                )
                return
            }
            distance = abs(nearest.off)
            scrollBy(nearest.row.top + CGFloat(nearest.off) * nearest.row.height - kept.top)
        }
    }

    /// Scroll `distance` further down at once. A drag under way goes on from
    /// there. A coast ends there: its next step can start from the offset before
    /// the change instead, and so lose the rows' place.
    private func scrollBy(_ distance: CGFloat) {
        guard let scroll, distance != 0 else { return }
        if scroll.isDecelerating { scroll.stopScrollingAndZooming() }
        let inset = scroll.adjustedContentInset
        let end = scroll.contentSize.height + inset.bottom - scroll.bounds.height
        scroll.contentOffset.y = max(-inset.top, min(end, scroll.contentOffset.y + distance))
        layOutRows(in: scroll)
    }

    /// Lay out the rows on screen, and the content of each. A cell that the
    /// `List` uses again for another row gives its view that row's id once the
    /// cell's content lays out, which the scroll view's own layout can leave
    /// for a later turn of the run loop.
    private func layOutRows(in scroll: UIScrollView) {
        scroll.layoutIfNeeded()
        for view in views.allObjects where view.isShown(in: scroll) {
            var content: UIView = view
            while content !== scroll, let next = content.superview {
                content.setNeedsLayout()
                content = next
            }
        }
        scroll.layoutIfNeeded()
    }
}

/// The view behind a row, which says where the row is in its `List`.
private struct KeptListRowAnchor<ID: Hashable>: UIViewRepresentable {
    let id: ID
    let kind: IosKeptListRow
    let rows: IosKeptListRows<ID>

    @Environment(BugReports.self)
    private var bugReports

    func makeUIView(context _: Context) -> RowView {
        RowView(id: id, kind: kind, rows: rows, bugReports: bugReports)
    }

    func updateUIView(_ view: RowView, context _: Context) {
        view.id = id
        view.kind = kind
    }

    final class RowView: UIView {
        var id: ID
        var kind: IosKeptListRow
        private let rows: IosKeptListRows<ID>
        private let bugReports: BugReports

        init(
            id: ID,
            kind: IosKeptListRow,
            rows: IosKeptListRows<ID>,
            bugReports: BugReports
        ) {
            self.id = id
            self.kind = kind
            self.rows = rows
            self.bugReports = bugReports
            super.init(frame: .zero)
            isUserInteractionEnabled = false
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) { nil }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            guard window != nil else { return }
            rows.add(self, reportingTo: bugReports)
        }

        /// Whether the row shows in `scroll`: a `List` hides a row's view that
        /// it keeps to use again.
        func isShown(in scroll: UIScrollView) -> Bool {
            var view: UIView = self
            while view !== scroll {
                guard !view.isHidden, let next = view.superview else { return false }
                view = next
            }
            return true
        }
    }
}

/// Only this modifier reads the shown rows, so a change of the rows redraws
/// nothing around the `List`.
private struct KeepsTopListRow<ID: Hashable, Revision: Equatable>: ViewModifier {
    let rows: IosKeptListRows<ID>
    let shown: @MainActor () -> IosShownListRows<Revision>
    let follows: @MainActor () -> Bool
    let keep: @MainActor (Bool) -> Void
    let place: @MainActor (ID) -> Int?

    @Environment(BugReports.self)
    private var bugReports

    /// Where the `List` is scrolled in its content.
    private struct Scrolled: Equatable {
        let offset: CGFloat
        let height: CGFloat
    }

    @State
    private var before = RowsBefore<IosShownListRows<Revision>, [IosKeptListRows<ID>.Row]>()

    func body(content: Content) -> some View {
        let shown = shown()
        // The rows stand where the last layout put them until the change this
        // body sees lays them out.
        before.take(shown) {
            rows.atTop ? nil : rows.startingOnScreen.filter { $0.kind != .unread }
        }
        return
            content
            .onScrollGeometryChange(for: Scrolled.self) {
                Scrolled(offset: $0.contentOffset.y, height: $0.contentSize.height)
            } action: { _, _ in
                tellList()
            }
            .onAppear { tellList() }
            .onChange(of: follows()) { tellList() }
            .onChange(of: shown) { old, new in
                if old.list == new.list, let kept = before.kept {
                    rows.putBack(kept, place: place, reportingTo: bugReports)
                }
                tellList()
            }
    }

    /// Tell the list whether the `List` keeps one of its rows on top.
    private func tellList() {
        let top = rows.startingOnScreen.first
        keep(follows() && !rows.atTop && top.map { $0.kind != .aboveList } ?? false)
    }
}
