import BaeKit
import Foundation
import Observation

/// Opens the live reads for History and keeps the last plays visible until
/// both the rows and the count for the next choice answer.
@MainActor
@Observable
public final class HistoryStore: TopRowKeeping {
    /// The filter on screen and the identity of its reads.
    public struct Shown: Sendable {
        public let person: String?
        public let epoch: LoadEpoch
    }

    private struct Active {
        let person: String?
        let list: HistoryList
    }

    private var active: Active?

    public var shown: Shown? {
        active.map { Shown(person: $0.person, epoch: $0.list.loadEpoch) }
    }

    /// How many positions History's stack lays out, which keeps its top row
    /// (`PaginatedList.stackPositionCount`).
    public var stackPositionCount: Int? { active?.list.stackPositionCount }

    /// The list on screen's `topRowMovedBy`, 0 while none is.
    public var topRowMovedBy: Int { active?.list.topRowMovedBy ?? 0 }

    public var count: LibraryListCount? { active?.list.count }
    public var initialLoadError: DisplayError? { active?.list.initialLoadError }

    /// The displayed filter and its menu, from the same list.
    public struct Filter {
        public let person: String?
        public let words: HistoryWords.Menu
    }

    public var filter: Filter? {
        guard let active, let count = active.list.count else { return nil }
        return Filter(
            person: active.person,
            words: HistoryWords.Menu(extra: count.extra)
        )
    }

    @ObservationIgnored
    private let library: Library
    @ObservationIgnored
    private let onError: (any Error) -> Void
    @ObservationIgnored
    private var opening: HistoryList?
    @ObservationIgnored
    private var viewport: (height: CGFloat, rowHeight: CGFloat)?

    /// Whether the screen keeps its top play where it is when plays come or
    /// go above it.
    @ObservationIgnored
    private var keepsTopRow = false

    public init(library: Library, onError: @escaping (any Error) -> Void) {
        self.library = library
        self.onError = onError
    }

    /// Tell the lists on screen and opening which play is on top.
    public func showTop(_ row: RowLoadID?, kept: Bool) {
        keepsTopRow = kept
        active?.list.showTop(row, kept: kept)
        opening?.showTop(row, kept: kept)
    }

    /// Show one person's plays, or everyone's when `person` is nil. The
    /// caller's task lasts until the new reads answer or it is cancelled.
    public func show(person: String?) async {
        guard !Task.isCancelled else { return }
        opening?.cancel()
        // The person's plays read before are on screen already: read them
        // again in place.
        if let active, active.person == person {
            opening = nil
            active.list.resume()
            return
        }
        let list = HistoryList(
            queries: library.historyList(person),
            onError: onError
        )
        list.replace(active?.list)
        list.keepsTopRow = keepsTopRow
        if let viewport {
            list.fit(height: viewport.height, rowHeight: viewport.rowHeight)
        }
        opening = list
        defer {
            if opening === list { opening = nil }
        }
        await list.loadInitial()
        if !Task.isCancelled, opening === list {
            await list.waitForAnswers()
        }
        guard !Task.isCancelled, opening === list else {
            list.cancel()
            return
        }
        let old = active
        active = Active(person: person, list: list)
        old?.list.cancel()
    }

    public func row(at position: Int) -> BridgeHistoryPlay? {
        active?.list.row(at: position)
    }

    /// The rows the list's view last delivered.
    public var delivered: ListViewDelivery<BridgeHistoryPlay>? {
        active?.list.delivered
    }

    /// Advances when the plays on screen change (`PaginatedList`).
    public var contentRevision: UInt64 { active?.list.contentRevision ?? 0 }

    public func hold(_ row: RowLoadID) async {
        await list(for: row.epoch)?.holdPage(containing: row.index)
    }

    public func fit(height: CGFloat, rowHeight: CGFloat, for epoch: LoadEpoch) {
        list(for: epoch)?.fit(height: height, rowHeight: rowHeight)
    }

    /// Fits the read to the scroll view's viewport, even while the next
    /// filter's list has yet to answer.
    public func fitViewport(height: CGFloat, rowHeight: CGFloat) {
        guard height > 0 else { return }
        viewport = (height, rowHeight)
        active?.list.fit(height: height, rowHeight: rowHeight)
        opening?.fit(height: height, rowHeight: rowHeight)
    }

    public func retry(_ epoch: LoadEpoch) async {
        guard !Task.isCancelled, let list = list(for: epoch),
            list.initialLoadError != nil
        else { return }
        await list.loadInitial()
    }

    /// Stop the pending and displayed reads when History leaves the screen.
    /// The plays drawn stay, and `show` of the same person reads them again.
    public func cancel() {
        opening?.cancel()
        opening = nil
        active?.list.cancel()
    }

    private func list(for epoch: LoadEpoch) -> HistoryList? {
        guard active?.list.loadEpoch == epoch else { return nil }
        return active?.list
    }
}
