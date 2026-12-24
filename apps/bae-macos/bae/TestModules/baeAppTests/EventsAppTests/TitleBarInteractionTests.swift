import AppKit
import BaeKit
import FakeCore
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §2.1 *Browsing* and *The person's menu*, §6.4 *The Activity
/// button*, and §9.1: the title bar's section tabs, the person's menu, the
/// Activity button and the main menu's commands whose result shows in the
/// main window.
@MainActor
@Suite("Title bar and menu interactions", .serialized)
struct TitleBarInteractionTests {
    @Test("A click on Import in the title bar shows Import")
    func importTabShowsImport() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            let tab = try run.middle(of: "Import", as: .tab)
            try await run.checkBudget(.showImportSection) {
                try run.click(at: tab)
            }
            #expect(run.target.uiStore.activeSection == .importing)
            #expect(try !run.lists(album))
        }
    }

    @Test("A click on Library in the title bar shows the albums again")
    func libraryTabShowsTheAlbums() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            try await run.showImport()
            let tab = try run.middle(of: "Library", as: .tab)
            try await run.checkBudget(.showLibrarySection) {
                try run.click(at: tab)
            }
            #expect(run.target.uiStore.activeSection == .library)
            #expect(try run.lists(album))
        }
    }

    @Test("Playlists in the person's menu opens the list of playlists")
    func playlistsInThePersonsMenuOpensTheList() async throws {
        try await Self.open { _, run in
            try await run.withKeyFocus {
                let avatar = try run.middle(of: "Your menu", as: .popUpButton)
                try await run.checkBudget(.openPlaylistsFromPersonMenu) {
                    try await run.choose("Playlists", fromMenuAt: avatar)
                }
                _ = try run.playlistRow("Night Drive")
            }
        }
    }

    @Test("Done on Add a device from the person's menu ends the pairing")
    func doneOnAddDeviceEndsThePairing() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                let avatar = try run.middle(of: "Your menu", as: .popUpButton)
                try await run.choose("Add device…", fromMenuAt: avatar)
                let sheet = try await run.openSheet()
                try await run.settled("the pairing's code to show") {
                    try run.layerWords(in: sheet)
                        .contains("Scan or enter the code on the new device.")
                }
                let done = try run.listedControl(named: "Done", in: sheet)
                try await run.checkInteraction(
                    .closeAddDeviceFromPersonMenu,
                    on: app.line,
                    call: RecordedCall("endAddDevice", "1"),
                    answer: {}
                ) {
                    try run.window.closeSheet { try run.press(done) }
                    try await run.settled("the sheet to close") {
                        run.window.attachedSheet == nil
                    }
                }
            }
        }
    }

    @Test("A click on the Activity button shows what moves in its panel")
    func activityButtonShowsTheTransfers() async throws {
        try await Self.open { app, run in
            app.handle.deliverSyncIndicator(
                BridgeSyncIndicator(moving: true, held: false, failure: nil)
            )
            app.handle.deliverUploadingLine(
                BridgeUploadQueueActivity(
                    batch: BridgeTransferBatch(done: 1, total: 2),
                    wait: nil,
                    paused: false
                )
            )
            try await run.settled("the Activity button to show") {
                try run.element(named: "Activity", as: .button) != nil
            }
            try await run.withKeyFocus {
                let activity = try run.middle(of: "Activity", as: .button)
                try await run.checkBudget(.openActivityPanel) {
                    try run.click(at: activity)
                }
                _ = try await run.layerElement("Uploading")
                _ = try await run.layerControl(
                    named: "Open storage manager",
                    "Open storage manager"
                )
            }
        }
    }

    @Test("Toggle Queue in the View menu opens the queue beside the albums")
    func toggleQueueOpensTheQueue() async throws {
        try await Self.open { app, run in
            app.handle.deliverQueueStatus(.fake())
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkBudget(.toggleQueueFromViewMenu) {
                    try run.choose("Toggle Queue", in: "View")
                }
                let uiStore = run.target.uiStore
                #expect(uiStore.showSidePane)
                #expect(uiStore.sidePaneTab == .queue)
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    @Test("Full-Width Library in the View menu widens the albums")
    func fullWidthLibraryWidensTheAlbums() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                let capped = try Self.firstRowSpan(run)
                try await run.checkInteraction(
                    .fullWidthFromViewMenu,
                    on: app.line,
                    call: RecordedCall("setLibraryFullWidth", "true")
                ) {
                    try run.choose("Full-Width Library", in: "View")
                }
                #expect(run.target.configStore.config.libraryFullWidth)
                try await run.settled("the albums to widen") {
                    let row = try Self.firstRowSpan(run)
                    return row.lowerBound < capped.lowerBound
                        && row.upperBound > capped.upperBound
                }
                let menu = try run.menu("View")
                menu.update()
                #expect(
                    menu.item(withTitle: "Full-Width Library")?.state == .on
                )
            }
        }
    }

    @Test("Artists in the View menu shows the artists")
    func artistsInTheViewMenuShowsThem() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            try await run.withKeyFocus {
                try await run.checkBudget(.artistsFromViewMenu) {
                    try run.choose("Artists", in: "View")
                }
                #expect(
                    run.target.uiStore.libraryBrowserMode == .artists
                )
                #expect(try !run.lists(album), "\(run.shownWords())")
            }
        }
    }

    @Test("Shuffle Library in the Playback menu plays the library shuffled")
    func shuffleLibraryPlaysShuffled() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                try await run.checkInteraction(
                    .shuffleLibraryFromMenu,
                    on: app.line,
                    call: RecordedCall("playLibraryShuffled")
                ) {
                    try run.choose("Shuffle Library", in: "Playback")
                }
            }
        }
    }

    /// The title of the first album the grid draws.
    private static func firstAlbum(_ run: GridWindow) throws -> String {
        try #require(run.recording.cardRows().first?.first).title
    }

    /// From the left edge of the first card to the right edge of the last one
    /// in the grid's top row.
    private static func firstRowSpan(
        _ run: GridWindow
    ) throws -> ClosedRange<CGFloat> {
        let row = try #require(run.recording.cardRows().first)
        let first = try #require(row.first)
        let last = try #require(row.last)
        return first.frame.minX...last.frame.maxX
    }

    /// The main window over a fake core with a grid of albums and the
    /// household's playlists.
    private static func open(
        _ body: (FakeApp, GridWindow) async throws -> Void
    ) async throws {
        let albums = FakeAlbumPage.runLibrary()
        try await FakeApp.with(
            albums: albums,
            people: .runLibrary(albums: albums),
            cover: FakeAlbumPage.runCover,
            config: .fake(),
            playlists: .household(),
            playAnswer: .fake(.stopped)
        ) { app in
            app.handle.deliverSyncStatus(.fakeSynced())
            try await GridWindow.open(.landscape, on: app) { run in
                try await run.settled("the person's menu to show") {
                    try run.element(named: "Your menu", as: .popUpButton)
                        != nil
                }
                try await body(app, run)
            }
        }
    }
}
