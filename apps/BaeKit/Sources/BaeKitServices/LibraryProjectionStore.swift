import BaeKit
import BaeKitConcurrency
import BaeKitStore
import Foundation
import Observation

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
    /// the failure over it.
    public func failed(_ error: any Error) -> LibraryProjectionState<Value> {
        LibraryProjectionState(
            value: value,
            delivered: delivered,
            error: DisplayError(error)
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
    public private(set) var search = LibraryProjectionState<SearchResults>()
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
    /// The one live search the search field drives while it is open, and
    /// the pulls taking its values.
    @ObservationIgnored
    private var liveSearch: LibrarySearch?
    @ObservationIgnored
    private var searchDeliveries:
        ScreenSubscription<PulledValues<BridgeLibrarySearchSnapshot>>?
    /// Waits out typing before the query moves, so a burst of keystrokes is
    /// one query change.
    private let searchDebounce = CancellableTaskSlot()
    @ObservationIgnored
    private var searchQuery: String?
    /// The last value the live search delivered, whether or not the field
    /// still had its text then, until the search fails.
    @ObservationIgnored
    private var searchAnswer: BridgeLibrarySearchSnapshot?

    /// The clock the wait out of typing is measured on.
    @ObservationIgnored
    private let clock: any Clock<Duration>

    public init(
        library: Library,
        clock: any Clock<Duration> = ContinuousClock()
    ) {
        self.library = library
        self.workPage = WorkPageReader(library: library)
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
        search = LibraryProjectionState()
        searchDebounce.cancel()
        if query.isEmpty {
            if let liveSearch { setSearchQuery(nil, on: liveSearch) }
            return
        }
        let live = openSearch()
        let clock = clock
        searchDebounce.replace { [weak self] in
            do {
                try await clock.sleep(for: .milliseconds(300))
            }
            catch {
                return
            }
            guard self?.searchQuery == query else { return }
            self?.setSearchQuery(query, on: live)
        }
    }

    /// The live search, opened on first use. Its values are taken for as long
    /// as it stays open; each names the query it answers, and only an answer to
    /// the query standing now is shown.
    private func openSearch() -> LibrarySearch {
        if let liveSearch { return liveSearch }
        let live = library.librarySearch()
        liveSearch = live
        searchDeliveries = ScreenSubscription(
            live.values,
            onValue: { [weak self] snapshot in self?.applySearch(snapshot) },
            onError: { [weak self] error in self?.searchFailed(error) }
        )
        return live
    }

    private func applySearch(_ snapshot: BridgeLibrarySearchSnapshot) {
        searchAnswer = snapshot
        guard let answered = snapshot.query, searchQuery == answered else {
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

    private func searchFailed(_ error: any Error) {
        searchAnswer = nil
        search = search.failed(error)
    }

    /// Moves the live search to `query`. The search delivers nothing when it
    /// already reads that query, as when the text returns to it before the
    /// pause ends, so the value it delivered for that revision shows again.
    private func setSearchQuery(_ query: String?, on live: LibrarySearch) {
        do {
            let revision = try live.setQuery(query)
            if let searchAnswer, searchAnswer.requestRevision == revision {
                applySearch(searchAnswer)
            }
        }
        catch {
            search = LibraryProjectionState(error: DisplayError(error))
        }
    }

    public func deactivateWork(_ id: String) {
        guard workPage.workId == id else { return }
        workPage.close()
    }

    /// Close the live search: the search field is gone.
    public func deactivateSearch() {
        searchDebounce.cancel()
        searchDeliveries?.stop()
        searchDeliveries = nil
        searchQuery = nil
        searchAnswer = nil
        liveSearch = nil
    }
}
