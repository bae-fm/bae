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
public enum IosKeptListRow: Equatable {
    /// A row above those of the list that core reads for the screen.
    case aboveList
    /// A row of that list, read or not, at its place as the row was drawn.
    case ofList(DrawnListPlace)
    /// The row of what the person drags, which the `List` does not keep in
    /// place. `ofList` says whether it is among the rows of that list, where
    /// one on top counts as a row of the list.
    case dragged(ofList: Bool)
    /// A section's heading, which the `List` pins over the rows that scroll
    /// under it. A row that starts under it is not on top.
    case pinnedHeading
}

/// The rows a `List` shows: a `revision` that changes when they do, the
/// `list` that core reads for some of them, and that list's `topRowMovedBy`.
public struct IosShownListRows<Revision: Equatable>: Equatable {
    let list: LoadEpoch?
    let movedBy: Int
    let revision: Revision

    public init(list: LoadEpoch?, movedBy: Int, revision: Revision) {
        self.list = list
        self.movedBy = movedBy
        self.revision = revision
    }
}

extension View {
    /// Keep the top row of a `List` where it is on screen as rows come or go
    /// above it, each time the `shown` rows change. The row kept is the first
    /// one on screen that the person does not drag. A row of the list that core
    /// reads is found by its place, as far down the list as core moved it, so
    /// when it is gone the row that then has its place shows there. When a row
    /// above that list is gone, the next one on screen is kept. The `List`
    /// stays at its top while it is there, and stays at its offset when another
    /// `list` takes the place of the one the rows are of.
    ///
    /// `place` gives a `keptListRow` above the list its place among the rows as
    /// they are now, or nil once it is gone. `listPlace` gives the place among
    /// the rows of a place in the list, or nil past the list's end.
    ///
    /// `keep` hears, after each scroll and change, the first row of the list
    /// that starts on screen, nil while none does, and whether the `List` keeps
    /// it: while it is scrolled down with a row of the list on top.
    public func keepsTopListRow<ID: Hashable, Revision: Equatable>(
        _ rows: IosKeptListRows<ID>,
        shown: @escaping @MainActor () -> IosShownListRows<Revision>,
        keep: @escaping @MainActor (DrawnListPlace?, Bool) -> Void,
        place: @escaping @MainActor (ID) -> Int?,
        listPlace: @escaping @MainActor (Int) -> Int?
    ) -> some View {
        modifier(
            KeepsTopListRow(
                rows: rows,
                shown: shown,
                keep: keep,
                place: place,
                listPlace: listPlace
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

    private weak var scroll: UIScrollView? {
        didSet {
            guard scroll !== oldValue else { return }
            observations =
                scroll.map { scroll in
                    [
                        scroll.observe(\.contentOffset) { [weak self] _, _ in
                            MainActor.assumeIsolated { self?.changed() }
                        },
                        scroll.observe(\.contentSize) { [weak self] _, _ in
                            MainActor.assumeIsolated { self?.changed() }
                        },
                    ]
                } ?? []
        }
    }
    private var observations: [NSKeyValueObservation] = []
    private var changesContinuation: AsyncStream<Void>.Continuation?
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
                    detail: AppBug(
                        "a row is in no scroll view",
                        localDetail: "the row \(view.id)"
                    ),
                    to: bugReports
                )
            }
            return
        }
        self.scroll = scroll
        views.add(view)
        changed()
    }

    /// Gives one element at once, and one after the `List` scrolls, its content
    /// changes height, it adds a row's view or uses one for another row, or
    /// `changed` is called. Changes that come before the caller takes the
    /// element give one. SwiftUI's `onScrollGeometryChange` drops the later of
    /// many changes in one frame, the last one included, so this watches the
    /// scroll view.
    fileprivate func changes() -> AsyncStream<Void> {
        let (changes, continuation) = AsyncStream<Void>
            .makeStream(bufferingPolicy: .bufferingNewest(1))
        changesContinuation = continuation
        continuation.yield()
        return changes
    }

    fileprivate func changed() {
        changesContinuation?.yield()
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

    /// Lay out the rows, and return the first row of the list that core reads
    /// that starts on screen, and whether the `List` keeps it.
    fileprivate func layOutAndFindListTop() -> (top: DrawnListPlace?, kept: Bool) {
        guard let scroll else { return (nil, false) }
        scroll.layoutIfNeeded()
        let rows = startingOnScreen
        let top = rows.lazy
            .compactMap { row -> DrawnListPlace? in
                if case .ofList(let place) = row.kind {
                    place
                }
                else {
                    nil
                }
            }
            .first
        let listOnTop =
            switch rows.first?.kind {
            case .ofList, .dragged(ofList: true): true
            case .aboveList, .dragged(ofList: false), .pinnedHeading, nil: false
            }
        return (top, !atTop && listOnTop && top != nil)
    }

    /// The rows that start on screen below a pinned heading, the top one
    /// first.
    fileprivate var startingOnScreen: [Row] {
        let rows = onScreen
        // A heading at the top is pinned there, over the rows under it.
        let covered =
            rows.filter { $0.kind == .pinnedHeading && $0.top <= 0 }
            .map { $0.top + $0.height }
            .max() ?? 0
        return rows.filter { $0.kind != .pinnedHeading && $0.top >= covered }
    }

    /// Lay out the rows as they are now, and scroll until the first of `rows`
    /// that still has a place is as far below the top as it was. `place` gives
    /// a row's place among the rows as they are now, or nil once it has none.
    fileprivate func putBack(
        _ rows: [Row],
        place: (Row) -> Int?,
        reportingTo bugReports: BugReports
    ) {
        guard let scroll,
            let (kept, target) =
                rows
                .compactMap({ row in place(row).map { (row, $0) } })
                .first
        else { return }
        layOutRows(in: scroll)
        // The `List` builds the rows on screen alone and estimates the heights of
        // the rest, so a row that moved far is reached through the rows that
        // each scroll builds nearer to it.
        var distance = Int.max
        while true {
            let shown = onScreen
            if let now = shown.first(where: { place($0) == target }) {
                scrollBy(now.top - kept.top)
                return
            }
            let nearest =
                shown
                .compactMap { row in place(row).map { (row: row, off: target - $0) } }
                .min { abs($0.off) < abs($1.off) }
            guard let nearest, abs(nearest.off) < distance else {
                logger.reportBug(
                    operation: "keep a list's top row in place",
                    detail: AppBug(
                        "no row on screen is nearer to the kept one's place",
                        localDetail: "the place \(target)"
                    ),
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
        var id: ID {
            didSet { if id != oldValue { rows.changed() } }
        }
        var kind: IosKeptListRow {
            didSet { if kind != oldValue { rows.changed() } }
        }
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
    let keep: @MainActor (DrawnListPlace?, Bool) -> Void
    let place: @MainActor (ID) -> Int?
    let listPlace: @MainActor (Int) -> Int?

    @Environment(BugReports.self)
    private var bugReports

    @State
    private var before = RowsBefore<IosShownListRows<Revision>, [IosKeptListRows<ID>.Row]>()

    func body(content: Content) -> some View {
        let shown = shown()
        // The rows stand where the last layout put them until the change this
        // body sees lays them out.
        before.take(shown) {
            rows.atTop
                ? nil
                : rows.startingOnScreen.filter { row in
                    if case .dragged = row.kind {
                        false
                    }
                    else {
                        true
                    }
                }
        }
        return
            content
            .task {
                // A task runs between SwiftUI's updates. During one, a `List`
                // that has scrolled can have yet to add the views of its new
                // rows, and laying it out then does not add them.
                for await _ in rows.changes() {
                    let found = rows.layOutAndFindListTop()
                    keep(found.top, found.kept)
                }
            }
            .onChange(of: shown) { old, new in
                if old.list == new.list, let kept = before.kept {
                    rows.putBack(
                        kept,
                        place: { row in
                            switch row.kind {
                            case .aboveList: place(row.id)
                            case .ofList(let drawn):
                                listPlace(drawn.row(movedBy: new.movedBy))
                            case .dragged, .pinnedHeading: nil
                            }
                        },
                        reportingTo: bugReports
                    )
                }
                rows.changed()
            }
    }
}
