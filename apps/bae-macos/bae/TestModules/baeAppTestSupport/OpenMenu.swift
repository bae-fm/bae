import AppKit
import BaeKit
import Testing

@testable import ShotsHarness

/// bae's open menu, as VoiceOver and the tests read it: bae draws a menu in
/// a panel of its own whose content is a menu, each line an accessibility
/// element.
@MainActor
enum OpenMenu {
    /// The lines of the menu open now, or nil when none is open.
    static func lines() -> [NSAccessibilityElement]? {
        for window in NSApp.windows where window.isVisible {
            guard let content = window.contentView,
                content.accessibilityRole() == .menu
            else { continue }
            let children = content.accessibilityChildren() as? [Any] ?? []
            return children.compactMap { $0 as? NSAccessibilityElement }
        }
        return nil
    }

    /// Chooses a line once the menu has opened.
    static func choose(_ title: String) async throws {
        try await Wait.until("the menu to open") { lines() != nil }
        try press(title)
    }

    /// The line titled `title` of the open menus, a menu's submenu included.
    static func line(_ title: String) -> NSAccessibilityElement? {
        allLines().first { $0.accessibilityLabel() == title }
    }

    /// The titles of the open menus' lines, for a failure to say what they
    /// list.
    static func titles() -> [String] {
        allLines().compactMap { $0.accessibilityLabel() }
    }

    static func press(_ title: String) throws {
        let item = try #require(
            line(title),
            "The menu shows \(titles()). \(logEnd())"
        )
        try #require(item.accessibilityPerformPress())
    }

    /// The app log's last lines about its menus, for a failure to say which
    /// menus opened and why each closed.
    static func logEnd() -> String {
        guard let path = RunningApp.host.launchLogPath else {
            return "The test host has no log path."
        }
        RunningApp.host.flushLaunchLog()
        do {
            let log = try String(contentsOfFile: path, encoding: .utf8)
            let lines = log.split(separator: "\n")
                .filter { $0.contains(" [menu] ") }
                .suffix(4)
            return
                "The app's log about menus ends: \(lines.joined(separator: "\n"))"
        }
        catch {
            return "The test host could not read its log at \(path). \(error)"
        }
    }

    private static func allLines() -> [NSAccessibilityElement] {
        NSApp.windows.filter(\.isVisible)
            .compactMap(\.contentView)
            .filter { $0.accessibilityRole() == .menu }
            .flatMap { $0.accessibilityChildren() as? [Any] ?? [] }
            .compactMap { $0 as? NSAccessibilityElement }
    }
}
