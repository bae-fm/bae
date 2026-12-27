import AppKit
import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// File ▸ Open Library in the running app, over a fake host's libraries.
@MainActor
@Suite("Open Library in the running app", .serialized)
struct OpenLibraryMenuTests {
    private static let home = BridgeLibrary.fake(id: "library-1", name: "Home")
    private static let second = BridgeLibrary.fake(
        id: "library-2",
        name: "Second Home"
    )

    @Test("Open Library keeps its list when reading it again fails")
    func openLibraryKeepsTheListWhenReadingItAgainFails() async throws {
        try await Self.open(listing: [Self.home]) { run, delegate in
            run.app.host.listLibrariesFailure.change {
                $0 = .Diagnostic(category: .database, detail: "no list")
            }
            let reads = run.calls("listLibraries").count
            try await run.checkBudget(.mainWindow(.reloadLibrariesOnActivation))
            {
                delegate.applicationDidBecomeActive(
                    Notification(
                        name: NSApplication.didBecomeActiveNotification
                    )
                )
                try await run.settled("the libraries to be read again") {
                    run.calls("listLibraries").count == reads + 1
                }
            }
            #expect(Self.titles(delegate) == [Self.home.name])
        }
    }

    @Test(
        "With no library open the library commands are off, and a listed library's key opens it"
    )
    func welcomeMenuBarOpensAListedLibraryWithTheLibraryCommandsOff()
        async throws
    {
        let libraryCommands = [
            "File": [
                "Import Folder…", "Rename Library…", "Sync Now",
                "Reveal Library in Finder", "Copy Library ID",
                "Close Library",
            ],
            "Playback": [
                "Play / Pause", "Next Track", "Shuffle Library",
                "Pause Between Sides and Discs",
            ],
        ]
        try await Self.open(listing: [Self.home, Self.second]) {
            run,
            delegate in
            run.afterwards { delegate.appService?.deactivateMediaControls() }
            try await asApplicationDelegate(delegate) {
                try await Self.inTheMainMenu(of: delegate) {
                    try await run.withKeyFocus {
                        try run.key(.w, modifiers: [.command, .shift])
                        try await run.settled("the welcome to show") {
                            abs(run.window.frame.width - 690) <= 2
                        }
                        for (menu, commands) in libraryCommands {
                            #expect(
                                try run.enabled(commands, in: menu)
                                    .values.allSatisfy { !$0 },
                                "the \(menu) menu's library commands are off"
                            )
                        }
                        try run.key(.w, modifiers: [.command, .shift])
                        try run.key(.i, modifiers: .command)
                        try await run.settled()
                        #expect(run.calls("closeLibrary").count == 1)

                        try await run.checkBudget(
                            .welcome(.openWelcomeLibrary)
                        ) {
                            try run.key(.two, modifiers: [.command, .shift])
                            try await run.settled("the library to open") {
                                delegate.appService?.libraryId == Self.second.id
                            }
                        }
                        #expect(
                            try run.enabled(["Close Library"], in: "File")
                                == ["Close Library": true]
                        )
                    }
                }
            }
        }
    }

    /// The app's primary window over a library on a host that lists
    /// `libraries`, once Open Library lists them.
    private static func open(
        listing libraries: [BridgeLibrary],
        _ body: (GridWindow, AppDelegate) async throws -> Void
    ) async throws {
        try await FakeApp.with(albums: []) { app in
            app.host.libraries = libraries
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await run.settled("Open Library to list the libraries") {
                    titles(delegate) == libraries.map(\.name)
                }
                try await body(run, delegate)
            }
        }
    }

    /// The titles of the libraries that `delegate`'s Open Library lists.
    private static func titles(_ delegate: AppDelegate) -> [String] {
        delegate.openLibraryMenu.menu.items
            .prefix { !$0.isSeparatorItem }
            .map(\.title)
    }

    /// Puts `delegate`'s Open Library in the main menu, in place of the
    /// running app's, while `body` runs, so that its libraries' keys reach
    /// `delegate`.
    private static func inTheMainMenu(
        of delegate: AppDelegate,
        _ body: () async throws -> Void
    ) async throws {
        let item = try #require(
            NSApp.mainMenu?.items.first { $0.title == "File" }?.submenu?
                .item(withTitle: delegate.openLibraryMenu.menu.title)
        )
        let running = item.submenu
        item.submenu = delegate.openLibraryMenu.menu
        defer { item.submenu = running }
        try await body()
    }
}
