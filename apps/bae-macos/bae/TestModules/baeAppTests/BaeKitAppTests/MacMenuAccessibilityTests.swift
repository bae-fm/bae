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
        let window = Self.openWindow()
        let session = try #require(
            MacMenuSession.present(
                [
                    .item(MacMenuItem(verbatim: "First") {}),
                    .item(MacMenuItem(verbatim: "Second") {}),
                ],
                over: window,
                placement: .at(NSPoint(x: 300, y: 450)),
                appearance: HostedAppearance(
                    tone: .standard,
                    accent: .standard
                ),
                kind: .menu
            )
        )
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
        let window = Self.openWindow()
        let session = try #require(
            MacMenuSession.present(
                [
                    .item(MacMenuItem(verbatim: "First") {}),
                    .item(MacMenuItem(verbatim: "Second") {}),
                ],
                over: window,
                placement: .at(NSPoint(x: 300, y: 450)),
                appearance: HostedAppearance(
                    tone: .standard,
                    accent: .standard
                ),
                kind: .menu
            )
        )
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
        "a menu stays open while its window gives up the keys and takes them back",
        AppHost.foreground
    )
    func aMenuStaysOpenWhileItsWindowTakesTheKeysBack() async throws {
        let window = Self.openWindow()
        let other = Self.openWindow(x: 700)
        defer {
            window.close()
            other.close()
        }
        // Opened over a window that is not key, the menu's panel takes the
        // keys, and the window then takes them from it, as a late activation
        // that restores the window does.
        try await KeyFocusScope.makeKey(other)
        let session = try #require(Self.present(over: window))
        defer { session.close(.byOpener) }
        try await KeyFocusScope.makeKey(window)
        #expect(
            Self.openMenu != nil,
            "the menu closed when its window took the keys"
        )
    }

    @Test(
        "a menu closes when another window takes the keys",
        AppHost.foreground
    )
    func aMenuClosesWhenAnotherWindowTakesTheKeys() async throws {
        let window = Self.openWindow()
        let other = Self.openWindow(x: 700)
        defer {
            window.close()
            other.close()
        }
        try await KeyFocusScope.makeKey(window)
        let session = try #require(Self.present(over: window))
        defer { session.close(.byOpener) }
        #expect(Self.openMenu != nil)
        try await KeyFocusScope.makeKey(other)
        #expect(
            Self.openMenu == nil,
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
                tree.nodes.first { Self.popUpRoles.contains($0.role) },
                "the tree holds no pop-up"
            )
            #expect(node.description == "Choose")
            let control = try #require(
                try AccessibilityTree.elements(
                    of: window,
                    roles: Self.popUpRoles,
                    subject: "the menu button"
                )
                .first
            )
            #expect(
                AXUIElementPerformAction(control, kAXPressAction as CFString)
                    == .success
            )
            let menu = NSApp.windows.compactMap(\.contentView)
                .first { $0.accessibilityRole() == .menu }
            #expect(menu != nil, "pressing the pop-up opens no menu")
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
                tree.nodes.first { Self.popUpRoles.contains($0.role) },
                "the tree holds no pop-up"
            )
            #expect(node.description == "Choose")
        }
    }

    /// A titled window shown on screen for a menu to open over. The test
    /// closes it and then lets it go: a window that released itself on
    /// close would be released a second time, which crashes the test host.
    private static func openWindow(x: CGFloat = 200) -> NSWindow {
        let window = NSWindow(
            contentRect: NSRect(x: x, y: 200, width: 400, height: 300),
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.makeKeyAndOrderFront(nil)
        return window
    }

    /// Opens a menu of two lines over `window`.
    private static func present(over window: NSWindow) -> MacMenuSession? {
        MacMenuSession.present(
            [
                .item(MacMenuItem(verbatim: "First") {}),
                .item(MacMenuItem(verbatim: "Second") {}),
            ],
            over: window,
            placement: .at(NSPoint(x: 300, y: 450)),
            appearance: HostedAppearance(tone: .standard, accent: .standard),
            kind: .menu
        )
    }

    /// The content of the open menu's panel, or nil when no menu is open.
    private static var openMenu: NSView? {
        NSApp.windows.compactMap(\.contentView)
            .first { $0.accessibilityRole() == .menu }
    }

    /// The roles the accessibility API gives a pop-up and a pull-down.
    private static let popUpRoles: Set<String> = [
        kAXPopUpButtonRole, kAXMenuButtonRole,
    ]
}
