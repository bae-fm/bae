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

    /// The lines of a menu, as its builder lists them.
    static func lines(
        @MacMenuBuilder _ lines: () -> [MacMenuEntry]
    ) -> [MacMenuEntry] {
        lines()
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
            panel: { PointerAnsweringMenuPanel() },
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

    /// The pointer comes onto the open menu from outside it, to the middle of
    /// the line titled `title`.
    static func enter(_ title: String) throws {
        let line = try middle(of: title)
        try HostedInput.hover(at: line.point, in: line.content, of: line.panel)
    }

    /// The pointer moves within the menu it entered to the middle of the line
    /// titled `title`.
    static func move(to title: String) throws {
        let line = try middle(of: title)
        try HostedInput.move(to: line.point, in: line.content, of: line.panel)
    }

    /// The pointer moves from the line titled `title` to the room beside its
    /// menu's face, on no line.
    static func moveOff(_ title: String) throws {
        let line = try middle(of: title)
        try HostedInput.move(
            to: NSPoint(x: MacMenuMetrics.shadowRoom / 2, y: line.point.y),
            in: line.content,
            of: line.panel
        )
    }

    /// Where an open menu's line is: its middle, in the coordinates of the
    /// panel that draws it, with the panel and its content.
    private struct LineMiddle {
        let point: NSPoint
        let content: NSView
        let panel: NSWindow
    }

    private static func middle(of title: String) throws -> LineMiddle {
        let line = try #require(
            OpenMenu.line(title),
            "The menu shows \(OpenMenu.titles())"
        )
        let content = try #require(line.accessibilityParent() as? NSView)
        let panel = try #require(content.window)
        let frame = line.accessibilityFrame()
        return LineMiddle(
            point: panel.convertPoint(
                fromScreen: NSPoint(x: frame.midX, y: frame.midY)
            ),
            content: content,
            panel: panel
        )
    }

    /// Clicks the middle of the open menu's line titled `title`, through the
    /// application's events, which the menu watches for a click outside it.
    static func click(_ title: String) throws {
        let line = try middle(of: title)
        try HostedInput.dispatchClick(at: line.point, in: line.panel)
    }

    /// The titles of the open menus' highlighted lines.
    static func highlighted() -> [String] {
        OpenMenu.titles()
            .filter { OpenMenu.line($0)?.isAccessibilitySelected() == true }
    }
}

/// A menu's panel that answers where the pointer is with the point its test
/// sets, as `PointerOutsideWindow` does.
private final class PointerAnsweringMenuPanel: MacMenuPanel,
    PointerAnsweringWindow
{
    var pointer = NSPoint(x: -1, y: -1)

    override var mouseLocationOutsideOfEventStream: NSPoint { pointer }
}
