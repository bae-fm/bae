import AppKit
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// The main menu's commands in the running app, sent as the person's keys
/// are.
@MainActor
@Suite("The main menu's section shortcuts")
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

    /// Start on the section `start`, press Command-`key`, and once `target`
    /// shows, the window that showed it is still the only main window, and
    /// the key window.
    private func assertSectionShortcutKeepsTheFocusedMainWindow(
        _ key: HostedInput.Key,
        from start: String,
        to target: String
    ) async throws {
        try await GridWindow.open(.landscape) { run in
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
                    "bae was \(NSApp.isActive ? "active" : "inactive"), and its key window was \(NSApp.keyWindow.map { "\(type(of: $0)) \($0.windowNumber)" } ?? "none"), not the test's window \(run.window.windowNumber)"
                )
            }
        }
    }
}
