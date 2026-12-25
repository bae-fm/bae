import AppKit
import ApplicationServices
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// How bae's menu answers an assistive technology that points at it.
@MainActor
@Suite("bae's menu to assistive technologies")
struct MacMenuAccessibilityTests {
    @Test(
        "a point on a line answers with that line, which makes it hittable",
        AppHost.foreground
    )
    func aPointOnALineIsTheLine() throws {
        let window = try MacMenuTestWindow.open()
        let session = try #require(MacMenuTestWindow.present(over: window))
        defer {
            session.close(.byOpener)
            window.close()
        }

        let content = try #require(
            NSApp.windows.compactMap(\.contentView)
                .first { $0.accessibilityRole() == .menu }
        )
        let lines = try #require(
            content.accessibilityChildren() as? [NSAccessibilityElement]
        )
        #expect(lines.count == 2)
        for line in lines {
            let frame = line.accessibilityFrame()
            let hit = content.accessibilityHitTest(
                NSPoint(x: frame.midX, y: frame.midY)
            )
            #expect(
                hit as AnyObject === line,
                "\(line.accessibilityLabel() ?? "") is what a point on it finds"
            )
        }
    }

    @Test(
        "each line is where the menu draws it, the first on top",
        AppHost.foreground
    )
    func eachLineIsWhereTheMenuDrawsIt() throws {
        let window = try MacMenuTestWindow.open()
        let session = try #require(MacMenuTestWindow.present(over: window))
        defer {
            session.close(.byOpener)
            window.close()
        }

        let content = try #require(
            NSApp.windows.compactMap(\.contentView)
                .first { $0.accessibilityRole() == .menu }
        )
        let panel = try #require(content.window).frame
        let lines = try #require(
            content.accessibilityChildren() as? [NSAccessibilityElement]
        )
        #expect(lines.count == 2)
        // The face sits in the panel inside the room for its shadow, and its
        // lines inside its padding, the first at its top.
        let room = MacMenuMetrics.shadowRoom
        let padding = MacMenuMetrics.padding
        let height = MacMenuMetrics.itemHeight
        for (index, line) in lines.enumerated() {
            let frame = line.accessibilityFrame()
            let top = panel.maxY - room - padding - CGFloat(index) * height
            #expect(
                abs(frame.maxY - top) < 0.5 && abs(frame.height - height) < 0.5,
                "\(line.accessibilityLabel() ?? "") is at \(frame), drawn with its top at \(top)"
            )
            #expect(abs(frame.minX - (panel.minX + room + padding)) < 0.5)
        }
    }

    @Test(
        "VoiceOver hears the line under a title as the line's help",
        AppHost.foreground
    )
    func theLineUnderATitleIsTheLinesHelp() throws {
        let window = try MacMenuTestWindow.open()
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                [
                    .item(
                        MacMenuItem(
                            verbatim: "First",
                            detail: .text("The value under the title")
                        ) {}
                    ),
                    .item(
                        MacMenuItem(verbatim: "Second", detail: .spinner) {}
                    ),
                ]
            )
        )
        defer {
            session.close(.byOpener)
            window.close()
        }

        let lines = try #require(OpenMenu.lines())
        #expect(lines.map { $0.accessibilityLabel() } == ["First", "Second"])
        #expect(
            lines.map { $0.accessibilityHelp() }
                == ["The value under the title", nil]
        )
    }

    @Test(
        "a menu stays open while its window gives up the keys and takes them back",
        AppHost.foreground
    )
    func aMenuStaysOpenWhileItsWindowTakesTheKeysBack() async throws {
        let window = try MacMenuTestWindow.open()
        let other = try MacMenuTestWindow.open(x: 700)
        defer {
            window.close()
            other.close()
        }
        // Opened over a window that is not key, the menu's panel takes the
        // keys, and the window then takes them from it, as a late activation
        // that restores the window does.
        try await KeyFocusScope.makeKey(other)
        let session = try #require(MacMenuTestWindow.present(over: window))
        defer { session.close(.byOpener) }
        try await KeyFocusScope.makeKey(window)
        #expect(
            OpenMenu.lines() != nil,
            "the menu closed when its window took the keys"
        )
    }

    @Test(
        "a menu closes when another window takes the keys",
        AppHost.foreground
    )
    func aMenuClosesWhenAnotherWindowTakesTheKeys() async throws {
        let window = try MacMenuTestWindow.open()
        let other = try MacMenuTestWindow.open(x: 700)
        defer {
            window.close()
            other.close()
        }
        try await KeyFocusScope.makeKey(window)
        let session = try #require(MacMenuTestWindow.present(over: window))
        defer { session.close(.byOpener) }
        #expect(OpenMenu.lines() != nil)
        try await KeyFocusScope.makeKey(other)
        #expect(
            OpenMenu.lines() == nil,
            "the menu stayed open over a window that lost the keys"
        )
    }

    @Test(
        "a menu button is a pop-up to VoiceOver, and pressing it opens the menu",
        AppHost.foreground
    )
    func aMenuButtonIsAPopUpThatPressOpens() async throws {
        let size = NSSize(width: 120, height: 44)
        try await SnapshotTestSupport.withHostedWindow(
            MacButton(
                kind: .plain,
                menu: {
                    MacMenuItem(verbatim: "First") {}
                }
            ) {
                Text(verbatim: "Choose")
            },
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the menu button"
            )
            let node = try #require(
                tree.nodes.first { HostedMenus.roles.contains($0.role) },
                "the tree holds no pop-up"
            )
            #expect(node.description == "Choose")
            let control = try #require(
                try AccessibilityTree.elements(
                    of: window,
                    roles: HostedMenus.roles,
                    subject: "the menu button"
                )
                .first
            )
            #expect(
                AXUIElementPerformAction(control, kAXPressAction as CFString)
                    == .success
            )
            #expect(
                OpenMenu.lines() != nil,
                "pressing the pop-up opens no menu"
            )
            try HostedMenus.close()
        }
    }

    @Test("a hidden view in a menu button's label leaves its pop-up")
    func aHiddenViewInTheLabelLeavesThePopUp() async throws {
        let size = NSSize(width: 120, height: 44)
        try await SnapshotTestSupport.withHostedWindow(
            MacButton(
                kind: .plain,
                menu: {
                    MacMenuItem(verbatim: "First") {}
                }
            ) {
                Text(verbatim: "Choose")
                    .background {
                        Color.clear.accessibilityHidden(true)
                    }
            },
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the menu button with a hidden background"
            )
            let node = try #require(
                tree.nodes.first { HostedMenus.roles.contains($0.role) },
                "the tree holds no pop-up"
            )
            #expect(node.description == "Choose")
        }
    }
}

/// How bae's menu opens from right to left.
extension MacMenuAccessibilityTests {
    @Test(
        "a submenu from right to left opens at its parent's left",
        AppHost.foreground
    )
    func aSubmenuFromRightToLeftOpensAtTheLeft() throws {
        let window = try MacMenuTestWindow.open(x: 700)
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                Self.linesWithSubmenu,
                layoutDirection: .rightToLeft
            )
        )
        defer {
            session.close(.byOpener)
            window.close()
        }

        try OpenMenu.press("More")

        let parent = try MacMenuTestWindow.face(listing: "More")
        let submenu = try MacMenuTestWindow.face(listing: "Inside")
        #expect(
            submenu.maxX == parent.minX + 4,
            "the submenu is at \(submenu), its parent at \(parent)"
        )
    }

    @Test(
        "the Left key opens a submenu from right to left, and Right closes it",
        AppHost.foreground
    )
    func theLeftKeyOpensASubmenuFromRightToLeft() throws {
        let window = try MacMenuTestWindow.open(x: 700)
        let session = try #require(
            MacMenuTestWindow.present(
                over: window,
                Self.linesWithSubmenu,
                layoutDirection: .rightToLeft
            )
        )
        defer {
            session.close(.byOpener)
            window.close()
        }

        try HostedInput.dispatch(.downArrow, in: window)
        try HostedInput.dispatch(.leftArrow, in: window)
        #expect(OpenMenu.titles().contains("Inside"))

        try HostedInput.dispatch(.rightArrow, in: window)
        #expect(OpenMenu.titles() == ["More"])
    }
}

/// What the tests of a submenu open.
extension MacMenuAccessibilityTests {
    /// A line that opens a submenu of one line.
    private static var linesWithSubmenu: [MacMenuEntry] {
        MacMenuSubmenu(verbatim: "More") {
            MacMenuItem(verbatim: "Inside") {}
        }
        .entries
    }
}
