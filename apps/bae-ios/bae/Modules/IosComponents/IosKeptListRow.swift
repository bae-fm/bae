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

extension View {
    /// Keep the top row of a `List` where it is on screen as rows come or go
    /// above it, each time `revision` changes. When the change takes the top
    /// row, the next one that stays is kept. The `List` stays at its top while
    /// it is there, and stays at its offset when another `list` takes the place
    /// of the one the rows are of. `place` gives a `keptListRow`'s place among
    /// the rows as they are now, or nil once it is gone.
    ///
    /// The list that `reading` gives is told to keep the top row while `follows`
    /// and while the top row is one of its own.
    ///
    /// A `List` scrolls to a row at its top, middle or bottom alone and takes no
    /// `ScrollPosition`, so the rows' own scroll view does the scrolling.
    public func keepsTopListRow<ID: Hashable, Revision: Equatable>(
        list: @escaping @MainActor () -> LoadEpoch?,
        reading: @escaping @MainActor () -> (any TopRowKeeping)?,
        follows: @escaping @MainActor () -> Bool,
        revision: @escaping @MainActor () -> Revision,
        place: @escaping @MainActor (ID) -> Int?
    ) -> some View {
        modifier(
            KeepsTopListRow(
                list: list,
                reading: reading,
                follows: follows,
                revision: revision,
                place: { id in (id.base as? ID).flatMap(place) }
            )
        )
    }

    /// Mark a row that a `List` can keep in place.
    public func keptListRow(id: some Hashable, _ kind: IosKeptListRow) -> some View {
        background { KeptListRowAnchor(id: AnyHashable(id), kind: kind) }
    }
}

extension EnvironmentValues {
    @Entry
    fileprivate var keptListRows: KeptListRowViews?
}

/// The built rows of a `List`, and the scroll view they are in.
@MainActor
private final class KeptListRowViews {
    /// A row on screen.
    struct Row {
        let id: AnyHashable
        let kind: IosKeptListRow
        /// How far below the top of the `List` the row starts.
        let top: CGFloat
        let height: CGFloat
    }

    private weak var scroll: UIScrollView?
    private let views = NSHashTable<KeptListRowAnchor.RowView>.weakObjects()

    func add(_ view: KeptListRowAnchor.RowView, in scroll: UIScrollView) {
        self.scroll = scroll
        views.add(view)
    }

    var atTop: Bool {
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
    var startingOnScreen: [Row] {
        onScreen.filter { $0.top >= 0 }
    }

    /// Lay out the rows as they are now, and scroll until the first of `rows`
    /// that still has a place is as far below the top as it was.
    func putBack(_ rows: [Row], place: (AnyHashable) -> Int?) {
        guard let scroll,
            let kept = rows.first(where: { place($0.id) != nil }),
            let target = place(kept.id)
        else { return }
        scroll.layoutIfNeeded()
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
                logger.error("The list has no row nearer to the one it keeps at place \(target)")
                return
            }
            distance = abs(nearest.off)
            scrollBy(nearest.row.top + CGFloat(nearest.off) * nearest.row.height - kept.top)
        }
    }

    private func scrollBy(_ distance: CGFloat) {
        guard let scroll, distance != 0 else { return }
        let inset = scroll.adjustedContentInset
        let end = scroll.contentSize.height + inset.bottom - scroll.bounds.height
        scroll.contentOffset.y = max(-inset.top, min(end, scroll.contentOffset.y + distance))
        scroll.layoutIfNeeded()
    }
}

/// The view behind a row, which says where the row is in its `List`.
private struct KeptListRowAnchor: UIViewRepresentable {
    let id: AnyHashable
    let kind: IosKeptListRow

    func makeUIView(context: Context) -> RowView {
        RowView(id: id, kind: kind, rows: context.environment.keptListRows)
    }

    func updateUIView(_ view: RowView, context _: Context) {
        view.id = id
        view.kind = kind
    }

    final class RowView: UIView {
        var id: AnyHashable
        var kind: IosKeptListRow
        private weak var rows: KeptListRowViews?

        init(id: AnyHashable, kind: IosKeptListRow, rows: KeptListRowViews?) {
            self.id = id
            self.kind = kind
            self.rows = rows
            super.init(frame: .zero)
            isUserInteractionEnabled = false
        }

        @available(*, unavailable)
        required init?(coder _: NSCoder) { nil }

        override func didMoveToWindow() {
            super.didMoveToWindow()
            guard window != nil else { return }
            guard
                let scroll = sequence(first: self as UIView, next: \.superview).lazy
                    .compactMap({ $0 as? UIScrollView }).first
            else {
                logger.error("The row \(String(describing: id)) is in no scroll view")
                return
            }
            rows?.add(self, in: scroll)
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

/// Only this modifier reads the revision, so a change of the rows redraws
/// nothing around the `List`.
private struct KeepsTopListRow<Revision: Equatable>: ViewModifier {
    let list: @MainActor () -> LoadEpoch?
    let reading: @MainActor () -> (any TopRowKeeping)?
    let follows: @MainActor () -> Bool
    let revision: @MainActor () -> Revision
    let place: @MainActor (AnyHashable) -> Int?

    private struct Shown: Equatable {
        let list: LoadEpoch?
        let content: Revision
    }

    /// Where the `List` is scrolled in its content.
    private struct Scrolled: Equatable {
        let offset: CGFloat
        let height: CGFloat
    }

    @State
    private var rows = KeptListRowViews()
    @State
    private var before = RowsBefore<Shown, [KeptListRowViews.Row]>()

    func body(content: Content) -> some View {
        let shown = Shown(list: list(), content: revision())
        // The rows stand where the last layout put them until the change this
        // body sees lays them out.
        before.take(shown) {
            rows.atTop ? nil : rows.startingOnScreen.filter { $0.kind != .unread }
        }
        return
            content
            .environment(\.keptListRows, rows)
            .onScrollGeometryChange(for: Scrolled.self) {
                Scrolled(offset: $0.contentOffset.y, height: $0.contentSize.height)
            } action: { _, _ in
                tellList()
            }
            .onChange(of: reading().map { ObjectIdentifier($0) }, initial: true) { tellList() }
            .onChange(of: follows()) { tellList() }
            .onChange(of: shown) { old, new in
                if old.list == new.list, let kept = before.kept {
                    rows.putBack(kept, place: place)
                }
                tellList()
            }
    }

    /// Tell the list whether the `List` keeps one of its rows on top.
    private func tellList() {
        guard let list = reading() else { return }
        let top = rows.startingOnScreen.first
        list.keepsTopRow =
            follows() && !rows.atTop && top.map { $0.kind != .aboveList } ?? false
    }
}
