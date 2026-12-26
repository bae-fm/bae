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
        builtRow(IosKeptListRows.Mark(id: id, kind: kind), in: rows.built)
    }
}

/// The built rows of a `List` that keeps its top row (`keepsTopListRow`).
///
/// A `List` scrolls to a row at its top, middle or bottom alone and takes no
/// `ScrollPosition`, so the rows' own scroll view does the scrolling
/// (`BuiltRows`).
@MainActor
public final class IosKeptListRows<ID: Hashable> {
    /// What a row is to the `List`.
    fileprivate struct Mark: Equatable {
        let id: ID
        let kind: IosKeptListRow
    }

    fileprivate typealias Row = BuiltRows<Mark>.Row

    fileprivate let built = BuiltRows<Mark>(in: .list)
    private var observations: [NSKeyValueObservation] = []
    private var changesContinuation: AsyncStream<Void>.Continuation?

    public init() {
        built.onJoin = { [weak self] in self?.observe($0) }
        built.onAdd = { [weak self] in self?.changed() }
        built.onMark = { [weak self] old, new in
            if old != new { self?.changed() }
        }
    }

    private func observe(_ scroll: UIScrollView) {
        observations = [
            scroll.observe(\.contentOffset) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.changed() }
            },
            scroll.observe(\.contentSize) { [weak self] _, _ in
                MainActor.assumeIsolated { self?.changed() }
            },
        ]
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
        guard let scroll = built.scrollView else { return true }
        return scroll.contentOffset.y <= -scroll.adjustedContentInset.top
    }

    /// The rows on screen, the top one first.
    private var onScreen: [Row] {
        guard let scroll = built.scrollView else { return [] }
        let screen = CGRect(origin: .zero, size: scroll.bounds.size)
        return built.rows
            .filter { $0.frame.intersects(screen) }
            .sorted { $0.frame.minY < $1.frame.minY }
    }

    /// Lay out the rows, and return the first row of the list that core reads
    /// that starts on screen, and whether the `List` keeps it.
    fileprivate func layOutAndFindListTop() -> (top: DrawnListPlace?, kept: Bool) {
        guard let scroll = built.scrollView else { return (nil, false) }
        scroll.layoutIfNeeded()
        let rows = startingOnScreen
        let top = rows.lazy
            .compactMap { row -> DrawnListPlace? in
                if case .ofList(let place) = row.mark.kind {
                    place
                }
                else {
                    nil
                }
            }
            .first
        let listOnTop =
            switch rows.first?.mark.kind {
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
            rows.filter { $0.mark.kind == .pinnedHeading && $0.frame.minY <= 0 }
            .map(\.frame.maxY)
            .max() ?? 0
        return rows.filter { $0.mark.kind != .pinnedHeading && $0.frame.minY >= covered }
    }

    /// Scroll until the first of `rows` that still has a place is as far below
    /// the top as it was. `place` gives a row's place among the rows as they are
    /// now, or nil once it has none.
    fileprivate func putBack(
        _ rows: [Row],
        place: (Mark) -> Int?,
        reportingTo bugReports: BugReports
    ) {
        guard
            let (kept, target) =
                rows
                .compactMap({ row in place(row.mark).map { (row, $0) } })
                .first
        else { return }
        let outcome = built.putBack(kept) { rows in
            rows.compactMap { row in
                place(row.mark).map { .init(row, down: target - $0) }
            }
        }
        switch outcome {
        case .inPlace: break
        case .unknown, .notReached:
            logger.reportBug(
                operation: "keep a list's top row in place",
                detail: AppBug(
                    "no row built is nearer to the kept one's place",
                    localDetail: "the place \(target)"
                ),
                to: bugReports
            )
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
                    if case .dragged = row.mark.kind {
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
                        place: { mark in
                            switch mark.kind {
                            case .aboveList: place(mark.id)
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
