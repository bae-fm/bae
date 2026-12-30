import BaeKit
import BaeKitStore
import Combine
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeTestSupport

@Suite("UiStore import folder picker")
struct UiStoreImportFolderPickerTests {
    @Test("duplicate requests share one active presentation")
    func duplicateRequestsShareOnePresentation() {
        let store = UiStore()

        #expect(!store.isImportFolderPickerPresented)
        store.setImportFolderPickerPresented(true)
        store.setImportFolderPickerPresented(true)

        #expect(store.isImportFolderPickerPresented)

        store.setImportFolderPickerPresented(false)
        store.setImportFolderPickerPresented(true)

        #expect(store.isImportFolderPickerPresented)
    }
}

@Suite("UiStore.libraryBrowserMode")
struct UiStoreLibraryBrowserModeTests {
    @Test("setLibraryBrowserMode sets the given value (absolute, idempotent)")
    func setModeIsAbsoluteAndIdempotent() {
        let store = UiStore()
        #expect(store.libraryBrowserMode == .albums)

        store.setLibraryBrowserMode(.composers)
        #expect(store.libraryBrowserMode == .composers)

        store.setLibraryBrowserMode(.composers)
        #expect(store.libraryBrowserMode == .composers)

        store.setLibraryBrowserMode(.artists)
        #expect(store.libraryBrowserMode == .artists)

        store.setLibraryBrowserMode(.albums)
        #expect(store.libraryBrowserMode == .albums)
    }

    @Test("openPerson opens the page in place and keeps the view")
    func openPersonKeepsTheView() {
        let store = UiStore()
        store.setLibraryBrowserMode(.artists)
        store.switchSection(.importing)

        store.openPerson("artist-1")

        #expect(store.libraryPages == [.person("artist-1")])
        #expect(store.libraryBrowserMode == .artists)
        #expect(store.activeSection == .library)
    }

    @Test("openWork opens the page in place and keeps the view")
    func openWorkKeepsTheView() {
        let store = UiStore()
        store.openWork("work-1")
        #expect(store.libraryPages == [.work("work-1")])
        #expect(store.libraryBrowserMode == .albums)
    }

    @Test("a page opened over a page stacks, and closing goes back one")
    func pagesStack() {
        let store = UiStore()
        store.openPerson("artist-1")
        store.openWork("work-1")
        store.openWork("work-1")
        #expect(store.libraryPages == [.person("artist-1"), .work("work-1")])

        store.closeLibraryPage(.person("artist-1"))
        #expect(store.libraryPages.count == 2)

        store.closeLibraryPage(.work("work-1"))
        #expect(store.libraryPages == [.person("artist-1")])
    }

    @Test("switching sections leaves the stack as it was")
    func switchingSectionsKeepsTheStack() {
        let store = UiStore()
        store.openPerson("artist-1")
        store.switchSection(.importing)
        store.switchSection(.library)
        #expect(store.libraryPages == [.person("artist-1")])
    }

    @Test("opening an album or another view leaves the pages")
    func albumAndViewsLeaveThePages() {
        let store = UiStore()
        store.openPerson("artist-1")
        store.navigateToAlbum("album-1")
        #expect(store.libraryPages.isEmpty)

        store.openPerson("artist-1")
        store.setLibraryBrowserMode(.composers)
        #expect(store.libraryPages.isEmpty)
    }

    @Test("navigateToLibraryRoot does not change libraryBrowserMode")
    func navigateToLibraryRootPreservesMode() {
        let store = UiStore()
        store.setLibraryBrowserMode(.composers)
        store.navigateToLibraryRoot()
        #expect(store.libraryBrowserMode == .composers)
        #expect(store.activeSection == .library)
    }

    @Test("navigateToAlbum switches to albums mode and library section")
    func navigateToAlbumSwitchesToAlbumsMode() {
        let store = UiStore()
        store.setLibraryBrowserMode(.composers)
        store.navigateToAlbum("album-1")
        #expect(store.libraryBrowserMode == .albums)
        #expect(store.activeSection == .library)
        #expect(store.selectedAlbumId == "album-1")
    }

    @Test("navigateToAlbum from artists mode switches to albums mode")
    func navigateToAlbumFromArtistsSwitchesToAlbumsMode() {
        let store = UiStore()
        store.setLibraryBrowserMode(.artists)
        store.navigateToAlbum("album-1")
        #expect(store.libraryBrowserMode == .albums)
        #expect(store.selectedAlbumId == "album-1")
    }

    @Test("navigateToAlbum records the release override")
    func navigateToAlbumRecordsReleaseOverride() {
        let store = UiStore()
        store.navigateToAlbum("album-1", releaseId: "release-9")
        #expect(store.selectedReleaseIdByAlbum["album-1"] == "release-9")
    }

    @Test("navigateToAlbum records the track it names for the album's page")
    func navigateToAlbumRecordsTheNamedTrack() {
        let store = UiStore()
        store.navigateToAlbum(
            "album-1",
            trackId: "track-7",
            releaseId: "release-9"
        )
        #expect(store.navigatedTrackIdByAlbum["album-1"] == "track-7")
        store.navigateToAlbum("album-1")
        #expect(store.navigatedTrackIdByAlbum["album-1"] == nil)
    }

    @Test("A release the person picks drops the track a navigation named")
    func pickedReleaseDropsTheNavigatedTrack() {
        let store = UiStore()
        store.navigateToAlbum(
            "album-1",
            trackId: "track-7",
            releaseId: "release-9"
        )
        store.selectRelease("release-2", inAlbum: "album-1")
        #expect(store.selectedReleaseIdByAlbum["album-1"] == "release-2")
        #expect(store.navigatedTrackIdByAlbum["album-1"] == nil)
    }

    @Test("navigateToAlbum sends the album and the track in it to the grid")
    @MainActor
    func navigateToAlbumSendsReveal() async throws {
        let store = UiStore()
        let received = CallLog<AlbumReveal>()
        let listening = store.albumReveals.requests.sink {
            received.record($0)
        }
        defer { listening.cancel() }

        store.navigateToAlbum("album-1", trackId: "track-7")

        try await Wait.until {
            received.all
                == [AlbumReveal(albumId: "album-1", trackId: "track-7")]
        }
    }

    @Test("flashTrack sends the track to the rows")
    func flashTrackSendsTrack() {
        let store = UiStore()
        var flashed: [String] = []
        let subscription = store.trackFlashes.sink { flashed.append($0) }
        defer { subscription.cancel() }

        store.flashTrack("track-7")
        store.flashTrack("track-7")

        #expect(flashed == ["track-7", "track-7"])
    }
}

/// What one listener to held requests has received so far.
final class RequestListener<Request> {
    private let log = CallLog<Request>()
    var received: [Request] { log.all }
    private var subscription: AnyCancellable?

    init(_ requests: HeldRequests<Request>) {
        subscription = requests.requests.sink { [unowned self] in
            log.record($0)
        }
    }

    func stop() {
        subscription?.cancel()
    }
}

@MainActor
@Suite("HeldRequests")
struct HeldRequestsTests {
    private typealias Listener = RequestListener<AlbumReveal>
    private let first = AlbumReveal(albumId: "album-1", trackId: "track-7")
    private let second = AlbumReveal(albumId: "album-2", trackId: nil)

    @Test("a listener gets each request as it comes")
    func listenerGetsRequests() async throws {
        let requests = HeldRequests<AlbumReveal>()
        let listener = Listener(requests)
        defer { listener.stop() }

        requests.send(first)
        requests.send(second)

        try await Wait.until { listener.received == [first, second] }
    }

    @Test(
        "the latest request sent with no listener goes to the next one, once"
    )
    func waitingRequestGoesToNextListenerOnce() async throws {
        let requests = HeldRequests<AlbumReveal>()
        requests.send(first)
        requests.send(second)

        let taker = Listener(requests)
        defer { taker.stop() }
        try await Wait.until { taker.received == [second] }

        // The next listener finds nothing waiting: the first request it
        // gets is the one sent after it began to listen.
        let later = Listener(requests)
        defer { later.stop() }
        requests.send(first)
        try await Wait.until { later.received == [first] }
        #expect(taker.received == [second, first])
    }

    @Test("a request sent once every listener stopped waits for the next")
    func requestAfterListenerStopsWaits() async throws {
        let requests = HeldRequests<AlbumReveal>()
        let stopped = Listener(requests)
        stopped.stop()

        requests.send(second)

        let next = Listener(requests)
        defer { next.stop() }
        try await Wait.until { next.received == [second] }
        #expect(stopped.received.isEmpty)
    }
}

@Suite("UiStore import queue interactions")
struct UiStoreImportQueueInteractionTests {
    @Test("refresh state is set and cleared by root")
    func refreshStateIsPerRoot() {
        let store = UiStore()
        store.setWatchedFolderRefreshing(Data("/music/first".utf8), true)
        store.setWatchedFolderRefreshing(Data("/music/second".utf8), true)
        store.setWatchedFolderRefreshing(Data("/music/first".utf8), false)

        #expect(
            !store.refreshingWatchedFolders.contains(Data("/music/first".utf8))
        )
        #expect(
            store.refreshingWatchedFolders.contains(Data("/music/second".utf8))
        )
    }
}

@Suite("UiStore new playlist sheet")
struct UiStoreNewPlaylistSheetTests {
    @Test("the New playlist sheet opens holding the tracks given")
    func opensWithItsTracks() {
        let store = UiStore()
        #expect(store.newPlaylistSheet == nil)

        store.presentNewPlaylist(
            NewPlaylistSheetState(
                picked: DraggedTracks(
                    list: .release,
                    trackIds: ["track-a", "track-b"]
                )
            )
        )

        #expect(
            store.newPlaylistSheet?.picked.trackIds == ["track-a", "track-b"]
        )
    }

    private static func openedSheet(
        in store: UiStore
    ) -> NewPlaylistSheetState {
        let sheet = NewPlaylistSheetState(
            picked: DraggedTracks(list: .release, trackIds: [])
        )
        store.presentNewPlaylist(sheet)
        return sheet
    }

    @Test("a create starts no second one while it runs")
    func oneCreateRunsAtATime() {
        let store = UiStore()
        let sheet = Self.openedSheet(in: store)

        #expect(store.startPlaylistWrite(of: sheet.id, in: \.newPlaylistSheet))
        #expect(!store.startPlaylistWrite(of: sheet.id, in: \.newPlaylistSheet))
        #expect(store.newPlaylistSheet?.write.isRunning == true)
    }

    @Test("a failed create lets the next one start, which drops its error")
    @MainActor
    func aFailedCreateLetsTheNextStart() {
        let store = UiStore()
        let sheet = Self.openedSheet(in: store)
        #expect(store.startPlaylistWrite(of: sheet.id, in: \.newPlaylistSheet))

        store.showNewPlaylistFailure(CocoaError(.fileNoSuchFile), of: sheet.id)
        #expect(store.newPlaylistSheet?.write.isRunning == false)
        #expect(store.newPlaylistSheet?.write.error != nil)

        #expect(store.startPlaylistWrite(of: sheet.id, in: \.newPlaylistSheet))
        #expect(store.newPlaylistSheet?.write.error == nil)
    }

    @Test("a sheet that is gone starts no create")
    func aGoneSheetStartsNoWrite() {
        let store = UiStore()
        let gone = Self.openedSheet(in: store)
        store.newPlaylistSheet = nil
        #expect(!store.startPlaylistWrite(of: gone.id, in: \.newPlaylistSheet))

        _ = Self.openedSheet(in: store)
        #expect(!store.startPlaylistWrite(of: gone.id, in: \.newPlaylistSheet))
        #expect(store.newPlaylistSheet?.write.isRunning == false)
    }
}

@Suite("UiStore edit playlist sheet")
struct UiStoreEditPlaylistSheetTests {
    private static func openedSheet(
        in store: UiStore
    ) -> EditPlaylistSheetState {
        let sheet = EditPlaylistSheetState(
            BridgePlaylistSummary(
                card: BridgePlaylistCard(
                    id: "playlist-a",
                    name: "Playlist Name",
                    sharing: .private,
                    trackCount: BridgeCountLabel(
                        key: "core.library.track_count",
                        count: 0
                    ),
                    cover: .single(cover: nil)
                ),
                owner: BridgeMemberRef(
                    member: "member-a",
                    name: "Person Name",
                    initials: "PN",
                    avatarVersion: nil
                ),
                yours: true,
                headerSharing: .private,
                totalDuration: nil
            )
        )
        store.openPlaylist("playlist-a")
        store.presentEditPlaylist(sheet)
        return sheet
    }

    @Test("a save starts no second one while it runs")
    func oneSaveRunsAtATime() {
        let store = UiStore()
        let sheet = Self.openedSheet(in: store)

        #expect(store.startPlaylistWrite(of: sheet.id, in: \.editPlaylistSheet))
        #expect(
            !store.startPlaylistWrite(of: sheet.id, in: \.editPlaylistSheet)
        )
        #expect(store.editPlaylistSheet?.write.isRunning == true)
    }

    @Test("a failed save lets the next one start, which drops its error")
    @MainActor
    func aFailedSaveLetsTheNextStart() {
        let store = UiStore()
        let sheet = Self.openedSheet(in: store)
        #expect(store.startPlaylistWrite(of: sheet.id, in: \.editPlaylistSheet))

        store.showEditPlaylistFailure(CocoaError(.fileNoSuchFile), of: sheet.id)
        #expect(store.editPlaylistSheet?.write.isRunning == false)
        #expect(store.editPlaylistSheet?.write.error != nil)

        #expect(store.startPlaylistWrite(of: sheet.id, in: \.editPlaylistSheet))
        #expect(store.editPlaylistSheet?.write.error == nil)
    }
}

@Suite("UiStore side pane")
struct UiStoreSidePaneTests {
    @Test("opening a playlist shows the side pane on Playlists with it open")
    func openingAPlaylistShowsItInThePane() {
        let store = UiStore()
        store.openPlaylist("playlist-a")
        #expect(store.showSidePane)
        #expect(store.sidePaneTab == .playlists)
        #expect(store.openPlaylistId == "playlist-a")
    }

    @Test("the Playlists tab keeps its open playlist across tabs and closing")
    func theOpenPlaylistOutlivesTabsAndClosing() {
        let store = UiStore()
        store.openPlaylist("playlist-a")
        store.selectSidePaneTab(.queue)
        store.setSidePanePresented(false)
        store.openSidePane(.playlists)
        #expect(store.openPlaylistId == "playlist-a")
    }

    @Test("deleting another playlist keeps the open one; deleting it goes back")
    func deletingTheOpenPlaylistGoesBackToTheList() {
        let store = UiStore()
        store.openPlaylist("playlist-a")
        store.closePlaylist("playlist-b")
        #expect(store.openPlaylistId == "playlist-a")
        store.closePlaylist("playlist-a")
        #expect(store.openPlaylistId == nil)
    }

    @Test("History keeps whose plays it shows across tabs and closing")
    func historyKeepsItsChoice() {
        let store = UiStore()
        store.openSidePane(.history)
        store.showHistory(of: "member-b")
        store.selectSidePaneTab(.queue)
        store.setSidePanePresented(false)
        store.openSidePane(.history)
        #expect(store.sidePaneTab == .history)
        #expect(store.historyPerson == "member-b")
    }
}

@Suite("UiStore documents")
struct UiStoreDocumentTests {
    @Test("the document opened last shows when an earlier read ends after it")
    @MainActor
    func theDocumentOpenedLastShows() async throws {
        let store = UiStore()
        let count = UnansweredCount()
        // A checked continuation waits through a cancellation, so the first
        // read ends when the test says, after the second open cancelled it.
        let (starts, start) = AsyncStream.makeStream(
            of: CheckedContinuation<Void, Never>.self
        )

        store.openDocument(name: "first.log", counting: count) {
            await withCheckedContinuation { start.yield($0) }
            return "First log"
        }
        var reads = starts.makeAsyncIterator()
        let endFirst = try #require(await reads.next())
        store.openDocument(name: "second.log", counting: count) { "Second log" }
        try await Wait.until { store.document?.name == "second.log" }
        endFirst.resume()
        try await Wait.until { count.value == 0 }

        #expect(store.document?.name == "second.log")
    }
}

@Suite("UiStore panel answers")
@MainActor
struct UiStorePanelTests {
    private struct PanelFailure: LocalizedError {
        var errorDescription: String? { "The panel gave no folder" }
    }

    @Test("a panel that fails chooses nothing and shows its error")
    func aFailedPanelShowsItsError() throws {
        let store = UiStore()

        let chosen: URL? = store.chosen(failureTitle: "Export failed") {
            throw PanelFailure()
        }

        #expect(chosen == nil)
        let shown = try #require(store.alert.errors.first)
        #expect(shown.title == "Export failed")
        #expect(shown.error.line == "The panel gave no folder")
    }

    @Test("a cancelled panel chooses nothing and shows no error")
    func aCancelledPanelShowsNothing() {
        let store = UiStore()

        let chosen: URL? = store.chosen(failureTitle: "Export failed") { nil }

        #expect(chosen == nil)
        #expect(store.alert.errors.isEmpty)
    }
}
