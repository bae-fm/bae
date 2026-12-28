import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Combine
import Foundation
import Observation
import os.log

private let logger = Logger.bae("LibraryProjectionStore")

public struct LibraryProjectionState<Value: Sendable>: Sendable {
    public let value: Value?
    public let delivered: Bool
    public let error: DisplayError?

    public init(
        value: Value? = nil,
        delivered: Bool = false,
        error: DisplayError? = nil
    ) {
        self.value = value
        self.delivered = delivered
        self.error = error
    }

    /// The state after a read failed: the value already shown stays, with
    /// `failure` over it, nil for a read that ended with nothing to show.
    public func failed(_ failure: DisplayError?) -> LibraryProjectionState<
        Value
    > {
        LibraryProjectionState(
            value: value,
            delivered: delivered,
            error: failure
        )
    }

    /// The same state with its value as `transform` gives it, such as a
    /// read's bridge rows in the app's own types.
    public func map<Mapped: Sendable>(
        _ transform: (Value) -> Mapped
    ) -> LibraryProjectionState<Mapped> {
        LibraryProjectionState<Mapped>(
            value: value.map(transform),
            delivered: delivered,
            error: error
        )
    }

    /// The state of a page that joins several reads, from what they hold
    /// now: the page the reads answered together (`.some(nil)` for a page
    /// the library lacks), with the failure of a read that failed, or `nil`
    /// while no read failed and they have not all answered. Each read keeps
    /// its last answer through a failure, so the state is the same whichever
    /// order the answers and the failure came in.
    public static func settled(
        failure: DisplayError?,
        answered: Value??
    ) -> LibraryProjectionState<Value>? {
        guard failure != nil || answered != nil else { return nil }
        return LibraryProjectionState(
            value: answered ?? nil,
            delivered: answered != nil,
            error: failure
        )
    }
}

extension LibraryProjectionState: Equatable where Value: Equatable {}

@MainActor
@Observable
public final class LibraryProjectionStore {
    /// What the work pane shows, which its five reads answer together.
    public var work: LibraryProjectionState<WorkPageValue> { workPage.state }
    /// Each failed read of the work pane's page.
    public var workReadFailures: AnyPublisher<DisplayError, Never> {
        workPage.readFailures
    }
    /// What the live search last delivered: a change of the text keeps it
    /// until the search answers the new text, and blank text empties it.
    public private(set) var search = LibraryProjectionState<SearchResults>()
    /// Whether the results `search` has answer the field's text.
    public var searchAnswersText: Bool {
        guard let answered = search.value?.query else { return false }
        return answered == searchQuery
    }
    /// Every playlist this device holds, read from the first
    /// `activatePlaylists()` until the library closes: the Playlists view's
    /// list.
    public internal(set) var playlists =
        LibraryProjectionState<[BridgePlaylistListRow]>()
    /// The person's own playlists, read beside `playlists`: the targets of a
    /// track's Add to playlist menu.
    public internal(set) var playlistAddTargets =
        LibraryProjectionState<[BridgePlaylistCard]>()
    /// Whether this device holds no playlist, read beside `playlists`.
    public internal(set) var playlistsEmpty = LibraryProjectionState<Bool>()
    /// Whether the person has no playlist of their own, read beside
    /// `playlistAddTargets`.
    public internal(set) var playlistAddTargetsEmpty =
        LibraryProjectionState<Bool>()
    /// Whether the person can make a playlist, read beside `playlists`.
    public internal(set) var canCreatePlaylist =
        LibraryProjectionState<Bool>()
    public internal(set) var playlistHead =
        LibraryProjectionState<BridgePlaylistHead>()
    public internal(set) var playlistEntries =
        LibraryProjectionState<[BridgePlaylistEntryRow]>()

    @ObservationIgnored
    let library: Library
    /// The work pane's reads, moved to the work it shows while it shows one
    /// and closed when it stops.
    @ObservationIgnored
    private let workPage: WorkPageReader
    /// The playlist page's two reads and the pulls of the playlists, which
    /// `LibraryProjectionStore+Playlists.swift` drives.
    @ObservationIgnored
    var playlistHeadReader: DetailReader<BridgePlaylistHead>?
    @ObservationIgnored
    var playlistEntriesReader: DetailReader<[BridgePlaylistEntryRow]>?
    /// The deletes that the shown playlist's page asked for. Each page that
    /// opens gets its own.
    @ObservationIgnored
    var playlistDeletes = PageDeletes<PlaylistPageRead>()
    /// What `activatePlaylist` was last given to call for a playlist that the
    /// library no longer holds.
    @ObservationIgnored
    var onMissingPlaylist: (@MainActor (String) -> Void)?
    @ObservationIgnored
    var playlistDeliveries:
        ScreenSubscription<PulledValues<[BridgePlaylistListRow]>>?
    @ObservationIgnored
    var playlistAddTargetDeliveries:
        ScreenSubscription<PulledValues<[BridgePlaylistCard]>>?
    @ObservationIgnored
    var playlistsEmptyDeliveries: ScreenSubscription<PulledValues<Bool>>?
    @ObservationIgnored
    var playlistAddTargetsEmptyDeliveries:
        ScreenSubscription<PulledValues<Bool>>?
    @ObservationIgnored
    var canCreatePlaylistDeliveries: ScreenSubscription<PulledValues<Bool>>?
    /// The one live search the search field drives while it is open.
    private struct OpenSearch {
        let live: LibrarySearch
        let deliveries:
            ScreenSubscription<PulledValues<BridgeLibrarySearchSnapshot>>
        /// What `setQuery` last returned, which the answers to the query the
        /// search reads carry.
        var revision: UInt64?
        /// The query last asked of the search, `nil` before the first and
        /// once the field is cleared.
        var query: String?
    }
    @ObservationIgnored
    private var openedSearch: OpenSearch?
    /// Waits out typing before the query moves, so a burst of keystrokes is
    /// one query change.
    private let searchDebounce = CancellableTaskSlot()
    /// The field's trimmed text.
    private var searchQuery: String?

    /// The clock the wait out of typing is measured on.
    @ObservationIgnored
    private let clock: any Clock<Duration>

    public init(
        library: Library,
        bugReporter: BugReports,
        clock: any Clock<Duration> = ContinuousClock()
    ) {
        self.library = library
        self.workPage = WorkPageReader(
            library: library,
            bugReporter: bugReporter
        )
        self.clock = clock
    }

    public func activateWork(_ id: String) {
        workPage.show(id)
    }

    /// Read the work's page again on fresh reads, after one failed.
    public func retryWork() {
        workPage.retry()
    }

    /// Follow the search field's text: the one live search moves to it once
    /// typing pauses. Empty text is no search, and reads nothing.
    public func activateSearch(_ rawQuery: String) {
        let query = rawQuery.trimmingCharacters(in: .whitespacesAndNewlines)
        guard searchQuery != query else { return }
        searchQuery = query
        searchDebounce.cancel()
        if query.isEmpty {
            search = LibraryProjectionState()
            setSearchQuery(nil)
            return
        }
        openSearch()
        searchDebounce.replace(after: .milliseconds(300), on: clock) {
            [weak self] in
            self?.setSearchQuery(query)
        }
    }

    /// Opens the live search on first use. Its values are taken for as long
    /// as it stays open.
    private func openSearch() {
        guard openedSearch == nil else { return }
        let live = library.librarySearch()
        let deliveries = ScreenSubscription(
            live.values,
            onValue: { [weak self] snapshot in self?.applySearch(snapshot) },
            onError: { [weak self] error in self?.searchReadFailed(error) }
        )
        openedSearch = OpenSearch(live: live, deliveries: deliveries)
    }

    /// Shows an answer to the query the search reads, also while the field's
    /// text differs from it. An answer for an earlier revision was on its way
    /// when the query moved, and is dropped.
    private func applySearch(_ snapshot: BridgeLibrarySearchSnapshot) {
        guard let answered = snapshot.query else { return }
        if let revision = openedSearch?.revision,
            snapshot.requestRevision != revision
        {
            return
        }
        search = LibraryProjectionState(
            value: SearchResults(
                bridge: snapshot.results,
                query: answered
            ),
            delivered: true
        )
    }

    /// A read of the live search failed. It shows only while the search has a
    /// query: after the field is cleared there is no search to say it of.
    private func searchReadFailed(_ error: any Error) {
        let failure = logger.failure("a library search read failed", error)
        guard openedSearch?.query != nil else { return }
        search = search.failed(failure)
    }

    /// Moves the live search to `query`. The search delivers nothing when it
    /// already reads that query, as when the text returns to it before the
    /// pause ends, so what it last delivered stays. A failure belongs to the
    /// query that failed, so a move to another query drops it.
    private func setSearchQuery(_ query: String?) {
        guard let opened = openedSearch else { return }
        openedSearch?.query = query
        do {
            let revision = try opened.live.setQuery(query)
            guard revision != opened.revision else { return }
            openedSearch?.revision = revision
            if search.error != nil {
                search = LibraryProjectionState(
                    value: search.value,
                    delivered: search.delivered
                )
            }
        }
        catch {
            let failure = logger.failure(
                "the library search could not take its text",
                error
            )
            // A cleared field has no search to say the failure of.
            guard query != nil else { return }
            search = search.failed(failure)
        }
    }

    public func deactivateWork(_ id: String) {
        guard workPage.workId == id else { return }
        workPage.close()
    }

    /// Close the live search: the search field is gone.
    public func deactivateSearch() {
        searchDebounce.cancel()
        openedSearch?.deliveries.stop()
        openedSearch = nil
        searchQuery = nil
        search = LibraryProjectionState()
    }
}
