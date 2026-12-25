import AppKit
import SwiftUI
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeAppTestSupport

/// The window a test opens a menu over, and the menu it opens there.
@MainActor
enum MacMenuTestWindow {
    /// A titled window shown `x` points from the leased display's left edge,
    /// for a menu to open over. The test
    /// closes it and then lets it go: a window that released itself on
    /// close would be released a second time, which crashes the test host.
    static func open(x: CGFloat = 200) throws -> NSWindow {
        let window = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: 400, height: 300),
            styleMask: [.titled],
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        try LeasedDisplay.put(
            window,
            at: .at { NSPoint(x: $0.minX + x, y: $0.minY + 200) }
        )
        window.makeKeyAndOrderFront(nil)
        return window
    }

    /// Opens a menu of `entries`, two one-line items unless given, over
    /// `window`, at a point in the window unless `placement` says where.
    static func present(
        over window: NSWindow,
        _ entries: [MacMenuEntry] = [
            .item(MacMenuItem(verbatim: "First") {}),
            .item(MacMenuItem(verbatim: "Second") {}),
        ],
        placement: MacMenuPlacement? = nil,
        layoutDirection: LayoutDirection = .leftToRight,
        clock: any Clock<Duration> = ContinuousClock(),
        onClose: @escaping @MainActor () -> Void = {}
    ) -> MacMenuSession? {
        MacMenuSession.present(
            entries,
            over: window,
            placement: placement
                ?? .at(
                    NSPoint(
                        x: window.frame.minX + 100,
                        y: window.frame.minY + 250
                    )
                ),
            origin: MacMenuOrigin(
                appearance: HostedAppearance(
                    tone: .standard,
                    accent: .standard
                ),
                layoutDirection: layoutDirection,
                clock: DebounceClock(clock),
                hosting: { $0 }
            ),
            kind: .menu,
            onClose: onClose
        )
    }

    /// The face of the open menu that lists `title`, on the screen, inside
    /// the room its panel keeps for the shadow.
    static func face(listing title: String) throws -> NSRect {
        let line = try #require(OpenMenu.line(title))
        let content = try #require(line.accessibilityParent() as? NSView)
        let room = MacMenuMetrics.shadowRoom
        return try #require(content.window).frame.insetBy(dx: room, dy: room)
    }

    /// Clicks the middle of the open menu's line titled `title`, through the
    /// application's events, which the menu watches for a click outside it.
    static func click(_ title: String) throws {
        let line = try #require(
            OpenMenu.line(title),
            "The menu shows \(OpenMenu.titles())"
        )
        let content = try #require(line.accessibilityParent() as? NSView)
        let panel = try #require(content.window)
        let frame = line.accessibilityFrame()
        try HostedInput.dispatchClick(
            at: panel.convertPoint(
                fromScreen: NSPoint(x: frame.midX, y: frame.midY)
            ),
            in: panel
        )
    }

    /// The titles of the open menus' highlighted lines.
    static func highlighted() -> [String] {
        OpenMenu.titles()
            .filter { OpenMenu.line($0)?.isAccessibilitySelected() == true }
    }
}
