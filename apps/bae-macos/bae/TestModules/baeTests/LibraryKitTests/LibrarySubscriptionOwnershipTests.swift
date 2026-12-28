import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import ScratchDefaults
import Testing

@testable import BaeKitTests
@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

/// Stands in for the album list: records the rows on screen its list
/// reports, and answers its view and the count with whatever rows a test
/// emits.
private final class AlbumListProbe: @unchecked Sendable {
    private let shown = Recorded<ClosedRange<Int>?>(nil)
    private let views = Feed<ListViewDelivery<BridgeAlbumAppearance>>()
    private let counts = Feed<LibraryListCount>()

    var queries: BridgeListQueries<BridgeAlbumAppearance> {
        BridgeListQueries(
            view: { [self] onScreen in
                shown.change { $0 = onScreen.positions }
                return ListViewQuery(
                    setVisible: { [self] rows in
                        shown.change { $0 = rows.positions }
                    },
                    values: PulledValues(read: { [self] in
                        ListViewAnswer(window: try await views.next())
                    })
                )
            },
            count: { [self] in
                PulledValues(read: { try await self.counts.next() })
            }
        )
    }

    /// Answer the view with `rows` from the top of the list, and the count
    /// with `total`.
    func emit(rows: [BridgeAlbum], total: UInt64) {
        guard isSubscribed else { return }
        let appearances = rows.map {
            BridgeAlbumAppearance(
                album: $0,
                primaryReleaseUnplayable: false,
                displayArtistLine: $0.artistLine
            )
        }
        views.emit(
            ListViewDelivery(start: 0, rows: appearances)
        )
        counts.emit(
            LibraryListCount(rows: total, items: total, extra: .library(.none))
        )
    }

    /// Fail one read of the view's rows.
    func failRead() {
        views.fail(
            BridgeError.Diagnostic(
                category: .internal,
                detail: "list read failed"
            )
        )
    }

    var isSubscribed: Bool { shown.value != nil }
}

/// Stands in for the live library search: records each query it is pointed
/// at and each time it is opened, keeps the revision of a query set again, and
/// delivers what a test emits.
private final class SearchProbe: @unchecked Sendable {
    private let lock = NSLock()
    private let recordedQueries = CallLog<String?>()
    private let opens = Counter()
    private let valuesAsked = Counter()
    private let refusesClear = Recorded(false)
    private var pending: [Result<BridgeLibrarySearchSnapshot, BridgeError>] = []
    private var waiter:
        CheckedContinuation<BridgeLibrarySearchSnapshot, any Error>?
    private var standing: (query: String?, revision: UInt64) = (nil, 0)

    func open() -> LibrarySearch {
        opens.increment()
        return LibrarySearch(
            setQuery: { [self] query in
                recordedQueries.record(query)
                if query == nil, refusesClear.value {
                    throw BridgeError.Diagnostic(
                        category: .internal,
                        detail: "the clear was refused"
                    )
                }
                return lock.withLock {
                    if query != standing.query {
                        standing = (query, standing.revision + 1)
                    }
                    return standing.revision
                }
            },
            values: PulledValues(read: { [self] in try await nextValue() })
        )
    }

    /// Has the search throw when it is pointed at no query.
    func refuseClear() {
        refusesClear.change { $0 = true }
    }

    var openCount: Int { opens.count }
    var lastQuery: String? { recordedQueries.all.last.flatMap { $0 } }
    var queries: [String?] { recordedQueries.all }
    /// How many times the search has been asked for a value. The store takes
    /// one value at a time and applies it before asking again, so an ask past
    /// a delivered value means that value has been handled, applied or not.
    var asks: Int { valuesAsked.count }

    func emitValue(query: String?, revision: UInt64) {
        deliver(
            .success(
                BridgeLibrarySearchSnapshot(
                    query: query,
                    results: BridgeSearchResults(
                        albums: [],
                        artists: [],
                        tracks: [],
                        composers: [],
                        works: [],
                        found: false,
                        sectionCounts: BridgeSearchSectionCounts(
                            albums: 0,
                            artists: 0,
                            tracks: 0,
                            composers: 0,
                            works: 0
                        )
                    ),
                    requestRevision: revision
                )
            )
        )
    }

    func emitError() {
        deliver(
            .failure(.Diagnostic(category: .internal, detail: "search failed"))
        )
    }

    private func deliver(
        _ value: Result<BridgeLibrarySearchSnapshot, BridgeError>
    ) {
        let waiter = lock.withLock {
            let waiter = self.waiter
            self.waiter = nil
            if waiter == nil { pending.append(value) }
            return waiter
        }
        waiter?.resume(with: value.mapError { $0 as any Error })
    }

    private func nextValue() async throws -> BridgeLibrarySearchSnapshot {
        try await withCheckedThrowingContinuation { continuation in
            let ready = lock.withLock {
                if pending.isEmpty {
                    waiter = continuation
                    return nil
                        as Result<BridgeLibrarySearchSnapshot, BridgeError>?
                }
                return pending.removeFirst()
            }
            valuesAsked.increment()
            if let ready {
                continuation.resume(with: ready.mapError { $0 as any Error })
            }
        }
    }
}

@Suite("LibraryProjectionStore search")
struct LibraryProjectionStoreSearchTests {
    @MainActor
    @Test("a new query keeps the previous results until it is answered")
    func queryChangeKeepsPreviousResults() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )

        store.activateSearch("query-a")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query-a" }
        probe.emitValue(query: "query-a", revision: 1)
        try await Wait.until { store.search.value?.query == "query-a" }
        #expect(store.search.delivered)
        #expect(store.searchAnswersText)

        store.activateSearch("query-b")

        #expect(store.search.value?.query == "query-a")
        #expect(!store.searchAnswersText)
        #expect(store.search.error == nil)

        try await clock.untilSleeps(begun: 2)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query-b" }
        // The search asked once on opening and once past the first answer;
        // its third ask comes only after it has handled this stale one.
        probe.emitValue(query: "query-stale", revision: 1)
        try await Wait.until { probe.asks >= 3 }
        #expect(
            store.search.value?.query == "query-a",
            "an answer to the old query is not shown"
        )

        probe.emitError()
        try await Wait.until { store.search.error != nil }

        #expect(store.search.value?.query == "query-a")
        #expect(!store.searchAnswersText)
        #expect(
            probe.openCount == 1,
            "typing moves one search, never opens another"
        )
    }
}

extension LibraryProjectionStoreSearchTests {
    @MainActor
    @Test("a failure after the field is cleared is logged and not shown")
    func aFailureAfterTheFieldIsClearedIsLogged() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )
        let logged = LogCapture()

        // The search's task starts here, so it logs to the capture too.
        LogCapture.$current.withValue(logged) {
            store.activateSearch("query")
        }
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }
        probe.emitValue(query: "query", revision: 1)
        try await Wait.until { store.search.value != nil }
        store.activateSearch("")

        probe.emitError()
        // The search asks again only after it has handled the failure: it
        // asked on opening, past the answer, and now past the failure.
        try await Wait.until { probe.asks >= 3 }

        #expect(
            logged.lines.contains {
                $0.hasPrefix("error [LibraryProjectionStore] ")
                    && $0.contains("search failed")
            },
            "\(logged.lines)"
        )
        #expect(store.search.error == nil)
    }

    @MainActor
    @Test("a clear that the search refuses is logged and not shown")
    func aFailureToClearTheSearchIsLogged() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )
        let logged = LogCapture()

        store.activateSearch("query")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }
        probe.emitValue(query: "query", revision: 1)
        try await Wait.until { store.search.value != nil }
        probe.refuseClear()
        LogCapture.$current.withValue(logged) {
            store.activateSearch("")
        }

        #expect(
            logged.lines.contains { $0.contains("the clear was refused") },
            "\(logged.lines)"
        )
        #expect(store.search.error == nil)
        probe.emitError()
        try await Wait.until { probe.asks >= 3 }
        #expect(store.search.error == nil)
    }

    @MainActor
    @Test(
        "typing again inside the pause moves the search once, to the last query"
    )
    func typingAgainMovesTheSearchOnce() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )

        store.activateSearch("qu")
        try await clock.untilSleeps(begun: 1)
        store.activateSearch("query")
        try await clock.untilSleeps(begun: 2)
        #expect(probe.queries.isEmpty, "nothing is asked while typing")
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }

        #expect(probe.queries == ["query"])
    }

    @MainActor
    @Test(
        "an answer that arrives while the text differs stays for when the text returns to it"
    )
    func returningToTheStandingQueryShowsItsAnswer() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )

        store.activateSearch("query")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }
        store.activateSearch("query-b")
        try await clock.untilSleeps(begun: 2)
        probe.emitValue(query: "query", revision: 1)
        try await Wait.until { store.search.value?.query == "query" }
        #expect(!store.searchAnswersText)

        store.activateSearch("query")

        #expect(store.searchAnswersText)
    }

    @MainActor
    @Test("a failure stays until the search moves to another query")
    func failureStaysWithItsQuery() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )

        store.activateSearch("query")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }
        probe.emitError()
        try await Wait.until { store.search.error != nil }

        store.activateSearch("query-b")
        try await clock.untilSleeps(begun: 2)
        store.activateSearch("query")
        try await clock.untilSleeps(begun: 3)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.queries.count == 2 }
        #expect(store.search.error != nil)

        store.activateSearch("query-b")
        try await clock.untilSleeps(begun: 4)
        clock.advance(by: .milliseconds(300))

        try await Wait.until { store.search.error == nil }
    }

    @MainActor
    @Test("clearing the field moves the search to no query, not to empty text")
    func clearingTheFieldIsNoQuery() async throws {
        let probe = SearchProbe()
        let clock = ManualClock()
        let store = LibraryProjectionStore(
            library: Library(librarySearch: { probe.open() }),
            bugReporter: BugReports.recording(),
            clock: clock
        )

        store.activateSearch("query")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(300))
        try await Wait.until { probe.lastQuery == "query" }

        store.activateSearch("  ")

        #expect(probe.queries == ["query", nil])
    }
}

@Suite("LibraryProjectionStore details")
struct LibraryProjectionStoreDetailTests {}

extension LibraryProjectionStoreDetailTests {
    @MainActor
    @Test(
        "the playlists are read once, whoever asks, and the page moves one read"
    )
    func playlistsAreReadOnceAndThePageMovesOneRead() async throws {
        let listings = PlaylistListingFeed([BridgePlaylistListRow]())
        let targets = PlaylistListingFeed([BridgePlaylistCard]())
        let playlistsEmpty = PlaylistListingFeed(true)
        let targetsEmpty = PlaylistListingFeed(true)
        let heads = DetailFeed<BridgePlaylistHead>()
        let entries = DetailFeed<[BridgePlaylistEntryRow]>()
        let store = LibraryProjectionStore(
            library: Library(
                playlistReads: PlaylistReads(
                    playlists: { listings.open() },
                    playlistAddTargets: { targets.open() },
                    playlistsEmpty: { own in
                        own ? targetsEmpty.open() : playlistsEmpty.open()
                    },
                    canCreatePlaylist: { .fixed(true) },
                    playlistHead: { heads.query() },
                    playlistEntries: { entries.query() }
                )
            ),
            bugReporter: BugReports.recording()
        )

        store.activatePlaylists()
        store.activatePlaylists()
        try await Wait.until {
            store.playlists.delivered && store.playlistAddTargets.delivered
                && store.playlistsEmpty.delivered
                && store.playlistAddTargetsEmpty.delivered
                && store.canCreatePlaylist.delivered
        }
        #expect(store.canCreatePlaylist.value == true)
        #expect(listings.opened == 1 && targets.opened == 1)
        #expect(playlistsEmpty.opened == 1 && targetsEmpty.opened == 1)

        store.activatePlaylist("playlist-1", onMissing: { _ in })
        store.activatePlaylist("playlist-2", onMissing: { _ in })
        heads.emit(id: "playlist-2", value: nil)
        entries.emit(id: "playlist-2", value: nil)
        try await Wait.until {
            store.playlistHead.delivered && store.playlistEntries.delivered
        }
        #expect(heads.opened == 1 && entries.opened == 1)
        #expect(heads.requested == ["playlist-1", "playlist-2"])
        #expect(entries.requested == ["playlist-1", "playlist-2"])

        store.deactivatePlaylist("playlist-1")
        #expect(!heads.isCancelled(read: 0))
        #expect(!entries.isCancelled(read: 0))
        store.deactivatePlaylist("playlist-2")
        try await Wait.until {
            heads.isCancelled(read: 0) && entries.isCancelled(read: 0)
        }
    }
}

/// Stands in for a read of playlists: answers once with none, then waits, and
/// counts the times it was opened.
private final class PlaylistListingFeed<Value: Sendable>: Sendable {
    private let opens = Counter()

    var opened: Int { opens.count }

    private let value: Value

    init(_ value: Value) { self.value = value }

    func open() -> PulledValues<Value> {
        opens.increment()
        let answered = AnsweredOnce()
        return PulledValues(read: { [value] in
            if answered.take() {
                return value
            }
            try await Task.sleep(for: .seconds(3600))
            throw CancellationError()
        })
    }
}

private final class AnsweredOnce: @unchecked Sendable {
    private let lock = NSLock()
    private var answered = false

    /// True the first time it is asked.
    func take() -> Bool {
        lock.withLock {
            defer { answered = true }
            return !answered
        }
    }
}

@Suite("LibraryBrowseSession album projection")
struct LibraryBrowseSessionAlbumProjectionTests {
    @MainActor
    @Test(
        "the app-owned album list updates count while no library view is mounted"
    )
    func unmountedListUpdatesAlbumTotal() async throws {
        let probe = AlbumListProbe()
        let session = LibraryBrowseSession(
            library: Library(
                albumList: { _, _ in .unmarked(probe.queries) }
            ),
            uiStore: UiStore(),
            defaults: ScratchDefaults()
        )
        #expect(session.albumTotal == nil)

        session.start()
        try await Wait.until { probe.isSubscribed }
        probe.emit(rows: [makeBridgeAlbum()], total: 1)
        try await Wait.until { session.albumTotal == 1 }

        #expect(session.albumTotal == 1)
    }

    @MainActor
    @Test("a failed first read shows in the list's place, with no alert")
    func failedFirstAlbumListReadShowsInTheListsPlace() async throws {
        let probe = AlbumListProbe()
        let uiStore = UiStore()
        let session = LibraryBrowseSession(
            library: Library(
                albumList: { _, _ in .unmarked(probe.queries) }
            ),
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )

        session.start()
        try await Wait.until { probe.isSubscribed }
        probe.failRead()
        // The slot shows its list once the first read answered or failed.
        try await Wait.until { session.albums.list != nil }
        let list = try #require(session.albums.list)

        #expect(list.initialLoadError?.detail == "list read failed")
        #expect(uiStore.alert.errors.isEmpty)
    }

    @MainActor
    @Test("a failure after the first answer goes to the window's alert")
    func failedAlbumListReadIsShown() async throws {
        let probe = AlbumListProbe()
        let uiStore = UiStore()
        let session = LibraryBrowseSession(
            library: Library(
                albumList: { _, _ in .unmarked(probe.queries) }
            ),
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )

        session.start()
        try await Wait.until { probe.isSubscribed }
        probe.emit(rows: [makeBridgeAlbum()], total: 1)
        try await Wait.until { session.albumTotal == 1 }
        probe.failRead()
        try await Wait.until { !uiStore.alert.errors.isEmpty }

        #expect(
            uiStore.alert.errors.map(\.error.detail) == ["list read failed"]
        )
        #expect(session.albums.list?.initialLoadError == nil)
    }

    @MainActor
    @Test("a list that answered after a failure shows its next failure too")
    func albumListReadThatFailsAgainIsShownAgain() async throws {
        let probe = AlbumListProbe()
        let uiStore = UiStore()
        let session = LibraryBrowseSession(
            library: Library(
                albumList: { _, _ in .unmarked(probe.queries) }
            ),
            uiStore: uiStore,
            defaults: ScratchDefaults()
        )

        session.start()
        try await Wait.until { probe.isSubscribed }
        probe.emit(rows: [makeBridgeAlbum()], total: 1)
        try await Wait.until { session.albumTotal == 1 }
        let list = try #require(session.albums.list)
        probe.failRead()
        try await Wait.until { !uiStore.alert.errors.isEmpty }
        let first = try #require(uiStore.alert.errors.first)
        uiStore.alert.dismiss(first.id)

        probe.emit(rows: [makeBridgeAlbum()], total: 1)
        try await Wait.until { !list.readFailed }
        probe.failRead()
        try await Wait.until { !uiStore.alert.errors.isEmpty }

        #expect(
            uiStore.alert.errors.map(\.error.detail) == ["list read failed"]
        )
    }

    @MainActor
    @Test("page eviction does not clear a selected album")
    func pageEvictionKeepsSelection() async throws {
        let pageProbe = AlbumListProbe()
        let selectionProbe = AlbumSelectionProbe()
        let session = LibraryBrowseSession(
            library: Library(
                albumList: { _, _ in .unmarked(pageProbe.queries) },
                albumSelection: { selectionProbe.query() }
            ),
            uiStore: UiStore(),
            defaults: ScratchDefaults()
        )

        session.start()
        try await Wait.until { pageProbe.isSubscribed }
        pageProbe.emit(
            rows: [
                makeBridgeAlbum(id: "album-a"),
                makeBridgeAlbum(id: "album-b"),
            ],
            total: 2
        )
        try await Wait.until {
            session.albums.list?.count?.rows == 2
        }
        session.albumSelection.setSelected(
            "album-a",
            selected: true
        )
        #expect(selectionProbe.requested.last == ["album-a"])

        pageProbe.emit(rows: [makeBridgeAlbum(id: "album-c")], total: 3)
        try await Wait.until {
            session.albums.list?.count?.rows == 3
        }

        #expect(session.albumSelection.contains("album-a"))
    }

    @MainActor
    @Test("a remote deletion clears the selected album")
    func remoteDeletionClearsSelection() async throws {
        let selectionProbe = AlbumSelectionProbe()
        let session = LibraryBrowseSession(
            library: Library(albumSelection: { selectionProbe.query() }),
            uiStore: UiStore(),
            defaults: ScratchDefaults()
        )

        session.albumSelection.setSelected(
            "album-a",
            selected: true
        )
        session.albumSelection.setSelected(
            "album-b",
            selected: true
        )
        selectionProbe.emit(
            requested: ["album-a", "album-b"],
            gone: ["album-a"]
        )
        try await Wait.until {
            !session.albumSelection.contains("album-a")
        }

        #expect(!session.albumSelection.contains("album-a"))
        #expect(session.albumSelection.contains("album-b"))
    }

    @MainActor
    @Test("changing the selection moves one read")
    func selectionMovesOneRead() async {
        let selectionProbe = AlbumSelectionProbe()
        let session = LibraryBrowseSession(
            library: Library(albumSelection: { selectionProbe.query() }),
            uiStore: UiStore(),
            defaults: ScratchDefaults()
        )

        session.albumSelection.setSelected(
            "album-a",
            selected: true
        )
        session.albumSelection.setSelected(
            "album-b",
            selected: true
        )
        session.albumSelection.setSelected(
            "album-a",
            selected: false
        )

        #expect(selectionProbe.opened == 1)
        #expect(
            selectionProbe.requested == [
                ["album-a"], ["album-a", "album-b"], ["album-b"],
            ]
        )
    }

    @MainActor
    @Test("ending the browse session cancels the selection read")
    func sessionEndCancelsObservation() async throws {
        let selectionProbe = AlbumSelectionProbe()
        var session: LibraryBrowseSession? = LibraryBrowseSession(
            library: Library(albumSelection: { selectionProbe.query() }),
            uiStore: UiStore(),
            defaults: ScratchDefaults()
        )
        weak let weakSession = session

        session?.albumSelection
            .setSelected("album-a", selected: true)
        session = nil
        try await Wait.until { selectionProbe.cancelled }

        #expect(weakSession == nil)
        #expect(selectionProbe.cancelled)
    }
}

/// Stands in for the album-selection read: records each selection it is
/// pointed at, and answers with whatever a test emits.
private final class AlbumSelectionProbe: @unchecked Sendable {
    private let lock = NSLock()
    private let opens = Counter()
    private let requests = CallLog<[String]>()
    private var pending: [BridgeAlbumSelectionSnapshot] = []
    private var waiter:
        CheckedContinuation<BridgeAlbumSelectionSnapshot, any Error>?
    private let wasCancelled = Recorded(false)

    var opened: Int { opens.count }
    var requested: [[String]] { requests.all }
    var cancelled: Bool { wasCancelled.value }

    func query() -> AlbumSelectionQuery {
        opens.increment()
        return AlbumSelectionQuery(
            setAlbums: { [self] ids in
                requests.record(ids)
            },
            values: PulledValues(
                read: { [self] in
                    try await withCheckedThrowingContinuation { continuation in
                        let ready: BridgeAlbumSelectionSnapshot? = lock.withLock
                        {
                            if pending.isEmpty {
                                waiter = continuation
                                return nil
                            }
                            return pending.removeFirst()
                        }
                        if let ready { continuation.resume(returning: ready) }
                    }
                },
                cancel: { [self] in
                    wasCancelled.change { $0 = true }
                }
            )
        )
    }

    func emit(requested: [String], gone: [String]) {
        let snapshot = BridgeAlbumSelectionSnapshot(
            requested: requested,
            gone: gone
        )
        let waiter:
            CheckedContinuation<BridgeAlbumSelectionSnapshot, any Error>? =
                lock.withLock {
                    if let waiter = self.waiter {
                        self.waiter = nil
                        return waiter
                    }
                    pending.append(snapshot)
                    return nil
                }
        waiter?.resume(returning: snapshot)
    }
}
