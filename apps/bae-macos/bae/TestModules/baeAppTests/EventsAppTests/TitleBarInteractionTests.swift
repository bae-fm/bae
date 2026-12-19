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

/// Spec, §2.1 *Browsing* and *The person's menu*, and §9.1: the title bar's
/// section tabs, the person's menu and the main menu's commands whose result
/// shows in the main window.
@MainActor
@Suite("Title bar and menu interactions", .serialized)
struct TitleBarInteractionTests {
    @Test("A click on Import in the title bar shows Import")
    func importTabShowsImport() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            let tab = try run.middle(of: "Import", as: .tab)
            try await Self.check(.showImportSection, in: run) {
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
            try await Self.check(.showLibrarySection, in: run) {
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
                try await Self.check(.openPlaylistsFromPersonMenu, in: run) {
                    try await run.choose("Playlists", fromMenuAt: avatar)
                }
                _ = try run.playlistRow("Night Drive")
            }
        }
    }

    @Test("Toggle Queue in the View menu opens the queue beside the albums")
    func toggleQueueOpensTheQueue() async throws {
        try await Self.open { _, run in
            try await run.withKeyFocus {
                try await Self.check(.toggleQueueFromViewMenu, in: run) {
                    try run.choose("Toggle Queue", in: "View")
                }
                let uiStore = run.target.uiStore
                #expect(uiStore.showSidePane)
                #expect(uiStore.sidePaneTab == .queue)
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    @Test("Full-Width Library in the View menu asks core for the full width")
    func fullWidthLibraryIsSaved() async throws {
        try await Self.open { app, run in
            try await run.withKeyFocus {
                try await Self.check(.fullWidthFromViewMenu, in: run) {
                    try run.choose("Full-Width Library", in: "View")
                }
                #expect(
                    app.line.calls.all.contains(
                        RecordedCall("setLibraryFullWidth", "true")
                    )
                )
                #expect(run.target.configStore.config.libraryFullWidth)
            }
        }
    }

    @Test("Artists in the View menu shows the artists")
    func artistsInTheViewMenuShowsThem() async throws {
        try await Self.open { _, run in
            let album = try Self.firstAlbum(run)
            try await run.withKeyFocus {
                try await Self.check(.artistsFromViewMenu, in: run) {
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
                try await Self.check(.shuffleLibraryFromMenu, in: run) {
                    try run.choose("Shuffle Library", in: "Playback")
                }
                #expect(
                    app.line.calls.all.contains(
                        RecordedCall("playLibraryShuffled")
                    )
                )
            }
        }
    }

    /// Performs `interaction` with `perform` and fails when the window did
    /// more work than its budget.
    private static func check(
        _ interaction: Interaction,
        in run: GridWindow,
        perform: () async throws -> Void
    ) async throws {
        let over = try await run.overBudget(interaction) {
            try await perform()
        }
        #expect(
            over.isEmpty,
            "\(interaction):\n\(over.joined(separator: "\n"))"
        )
    }

    /// The title of the first album the grid draws.
    private static func firstAlbum(_ run: GridWindow) throws -> String {
        try #require(run.recording.cardRows().first?.first).title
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
