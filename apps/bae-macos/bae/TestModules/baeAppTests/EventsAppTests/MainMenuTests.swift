import AppKit
import MacComponents
import Testing

@testable import BaeKitViews
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

/// The main menu's commands in the running app, sent as the person's keys
/// are.
@MainActor
@Suite("The main menu's commands", .serialized)
struct MainMenuTests {
    @Test("The Library shortcut keeps the focused main window")
    func libraryShortcutKeepsTheFocusedMainWindow() async throws {
        try await assertSectionShortcutKeepsTheFocusedMainWindow(
            .one,
            from: "import",
            to: "library"
        )
    }

    @Test("The Import shortcut keeps the focused main window")
    func importShortcutKeepsTheFocusedMainWindow() async throws {
        try await assertSectionShortcutKeepsTheFocusedMainWindow(
            .two,
            from: "library",
            to: "import"
        )
    }

    @Test("The Settings shortcut opens the Settings window")
    func settingsShortcutOpensTheSettingsWindow() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let delegate = run.app.appDelegate()
            let settings = try CompanionWindow(
                modalWindows: run.app.modalWindows,
                size: CGSize(width: 690, height: 600)
            )
            delegate.settingsWindow = settings.controller
            defer { settings.window.close() }
            try await asApplicationDelegate(delegate) {
                try await run.withKeyFocus {
                    #expect(!settings.window.isVisible)
                    try await run.checkBudget(.openSettingsWithShortcut) {
                        try run.key(.comma, modifiers: .command)
                    }
                    #expect(settings.window.isVisible)
                }
            }
        }
    }

    @Test("Storage Manager in the View menu opens its window")
    func storageManagerInTheViewMenuOpensItsWindow() async throws {
        try await GridWindow.openFake(.landscape) { run in
            let delegate = run.app.appDelegate()
            let storage = try CompanionWindow(
                modalWindows: run.app.modalWindows,
                size: CGSize(width: 1_100, height: 660)
            )
            delegate.storageManagerWindow = storage.controller
            defer { storage.window.close() }
            try await asApplicationDelegate(delegate) {
                try await run.withKeyFocus {
                    #expect(!storage.window.isVisible)
                    try await run.checkBudget(.openStorageManagerFromViewMenu) {
                        try run.choose("Storage Manager", in: "View")
                    }
                    #expect(storage.window.isVisible)
                }
            }
        }
    }

    @Test("Reveal Library in Finder says so when Finder shows no folder")
    func aLibraryFolderThatDoesNotOpenFromTheFileMenuShowsWhy() async throws {
        try await FakeApp.with(albums: []) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                run.panels.finderError = .failed
                try await run.withKeyFocus {
                    try await run.checkBudget(.revealLibraryRefused) {
                        try run.choose("Reveal Library in Finder", in: "File")
                        try await run.settled("the alert to open") {
                            run.window.attachedSheet != nil
                        }
                    }
                    let alert = try #require(run.window.attachedSheet)
                    let words = try run.alertWords(in: alert)
                    #expect(
                        words.contains {
                            $0.replacingOccurrences(of: "\u{00a0}", with: " ")
                                .contains(
                                    "Could not show the folder in Finder."
                                )
                        },
                        "\(words)"
                    )
                    #expect(
                        run.panels.opened
                            == [run.target.configStore.config.libraryPath]
                    )
                    HostedInput.press(try run.button("OK", of: alert))
                    try await run.settled("the alert to close") {
                        run.window.attachedSheet == nil
                    }
                }
            }
        }
    }

    @Test("The Toggle Queue shortcut opens the queue, once for each press")
    func toggleQueueShortcutRunsOnce() async throws {
        try await GridWindow.openFake(.landscape) { run in
            run.app.handle.deliverQueueStatus(.fake())
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkBudget(.toggleQueueWithShortcut) {
                    try run.key(.s, modifiers: [.command, .shift])
                }
                let uiStore = run.target.uiStore
                #expect(uiStore.showSidePane)
                #expect(uiStore.sidePaneTab == .queue)
                #expect(try run.lists("Queue is empty"))
            }
        }
    }

    /// Start on the section `start`, press Command-`key`, and once `target`
    /// shows, the window that showed it is still the only main window, and
    /// the key window.
    private func assertSectionShortcutKeepsTheFocusedMainWindow(
        _ key: HostedInput.Key,
        from start: String,
        to target: String
    ) async throws {
        try await GridWindow.openFake(.landscape) { run in
            try await run.withKeyFocus {
                if start == "import" { try await run.showImport() }

                try run.key(key, modifiers: .command)

                // The library announces no event when it shows again, so the wait
                // is on the section the window's store names.
                let uiStore = run.target.uiStore
                try await Wait.until("the \(target) section to show") {
                    uiStore.activeSection
                        == (target == "import" ? .importing : .library)
                }
                let windows = NSApp.windows.filter {
                    $0.isVisible && $0.canBecomeMain
                }
                #expect(windows == [run.window])
                #expect(
                    run.window.isKeyWindow,
                    "\(MacMenuSession.KeyHolder.now), not the test's window \(run.window.windowNumber)"
                )
            }
        }
    }
}
