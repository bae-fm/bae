import BaeKit
import BaeKitConcurrency
import Foundation
import Observation

/// How an artist picker opens the list of the artists that match a text: the
/// picker opens a separate list for each text, whose view and count are live
/// reads like any other list's.
public typealias ArtistSearchOpener =
    @Sendable (_ text: String) -> BridgeListQueries<BridgeArtistSearchResult>

extension BridgeArtistSearchResult: Identifiable {
    public var id: String { artist.personId }
}

/// The artists that match an artist search's text, a page at a time.
public typealias ArtistSearchList = PaginatedList<BridgeArtistSearchResult>

/// The rows a live search found, a page at a time.
public typealias SearchResultList<Row: Identifiable & Sendable & Equatable> =
    PaginatedList<Row> where Row.ID: Sendable

/// An artist picker's live search.
public typealias ArtistSearchResults = LiveSearchResults<
    BridgeArtistSearchResult
>

/// One picker's search while it is open: the list of the rows that match the
/// text typed last.
///
/// The search opens the new text's list, once typing pauses (`search`) or at
/// once (`show`), and keeps showing the previous text's list until the new
/// list's rows and count answer, so the results never blank between
/// keystrokes. When the new text's first read fails, no list shows and
/// `error` says why.
@MainActor
@Observable
public final class LiveSearchResults<Row: Identifiable & Sendable & Equatable>
where Row.ID: Sendable {
    /// What the text typed last finds; nil until the first read of a text's
    /// list returns, and nil when that first read failed.
    public private(set) var list: SearchResultList<Row>?
    /// Why the last text's first read failed, when no list is shown for it,
    /// else why a read of the shown list failed, until that read answers
    /// again.
    public var error: DisplayError? { firstReadError ?? list?.readError }
    private var firstReadError: DisplayError?

    @ObservationIgnored
    private let opener: @Sendable (_ text: String) -> BridgeListQueries<Row>
    @ObservationIgnored
    private let onError: @MainActor (DisplayError) -> Void
    private let pending = CancellableTaskSlot()
    @ObservationIgnored
    private var generation = 0
    /// The clock the wait out of typing is measured on.
    @ObservationIgnored
    private let clock: any Clock<Duration>

    /// Open the picker's search through `open`, which opens the list of the
    /// rows a text finds. `onError` hears of each read that fails, also one
    /// that fails as the read before it did, for a picker that says a failure
    /// as it happens. A picker that shows `error` passes none.
    public init(
        open: @escaping @Sendable (_ text: String) -> BridgeListQueries<Row>,
        onError: @escaping @MainActor (DisplayError) -> Void = { _ in },
        clock: any Clock<Duration> = ContinuousClock()
    ) {
        self.opener = open
        self.onError = onError
        self.clock = clock
    }

    /// Follow `text`: once typing pauses, its list replaces the one shown.
    public func search(_ text: String) {
        start(text, after: .milliseconds(200))
    }

    /// Show `text`'s list as soon as its query answers, with no wait for
    /// typing to pause.
    public func show(_ text: String) {
        start(text, after: .zero)
    }

    /// Read `text`'s list after `wait`, unless another text comes first.
    private func start(_ text: String, after wait: Duration) {
        generation += 1
        let current = generation
        let clock = clock
        pending.replace { [weak self] in
            if wait > .zero {
                do {
                    try await clock.sleep(for: wait)
                }
                catch {
                    return
                }
            }
            await self?.read(text, generation: current)
        }
    }

    private func read(_ text: String, generation current: Int) async {
        let next = PaginatedList<Row>(
            queries: opener(text),
            // A read that fails after the list's first read answered.
            onError: { [onError] error in
                if let failure = DisplayError(error) { onError(failure) }
            }
        )
        next.replace(list)
        await next.loadInitial()
        // The count too: a view that shows its rows under their count would
        // blank them if the list replaced the last one before the count came.
        await next.waitForAnswers()
        guard generation == current else {
            next.cancel()
            return
        }
        list?.cancel()
        if let failure = next.initialLoadError {
            next.cancel()
            list = nil
            firstReadError = failure
            onError(failure)
            return
        }
        list = next
        firstReadError = nil
    }

    /// End the search: the picker is closing.
    public func close() {
        pending.cancel()
        generation += 1
        list?.cancel()
    }
}
