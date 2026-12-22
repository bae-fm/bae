import AppKit
import ApplicationServices
import Testing

@testable import BaeKit
@testable import BaeKitViews
@testable import ShotsHarness
@testable import baeTestSupport

/// bae's menu controls in a hosted view tree. A menu control is a SwiftUI
/// button with no AppKit control behind it, so a test finds the controls as
/// an assistive client does, by the role the accessibility tree gives them.
/// It opens one with a click, and reads or presses the lines of the menu that
/// opens as VoiceOver does.
@MainActor
enum HostedMenus {
    /// The roles the accessibility API gives a pop-up and a pull-down.
    static let roles: Set<String> = [kAXPopUpButtonRole, kAXMenuButtonRole]

    /// The frame of every menu control of `host`'s window, in `host`'s
    /// coordinates, top to bottom and left to right.
    static func controls(in host: NSView) throws -> [NSRect] {
        let window = try #require(host.window)
        return try AccessibilityTree.read(of: window, subject: "the menus")
            .nodes
            .filter { roles.contains($0.role) }
            .sorted { first, second in
                if abs(
                    first.y + first.height / 2 - second.y - second.height / 2
                )
                    > 4
                {
                    return first.y < second.y
                }
                return first.x < second.x
            }
            .map { node in
                let center = node.center(in: window)
                return host.convert(
                    NSRect(
                        x: center.x - node.width / 2,
                        y: center.y - node.height / 2,
                        width: node.width,
                        height: node.height
                    ),
                    from: nil
                )
            }
    }

    /// The lines of the menu a click on the control at `frame` of `host`
    /// opens, or nil when the click opens none, as one on a disabled control
    /// does. The menu is closed again.
    static func titles(of frame: NSRect, in host: NSView) throws -> [String]? {
        guard let lines = try open(frame, in: host) else { return nil }
        let titles = lines.compactMap { $0.accessibilityLabel() }
        try close()
        return titles
    }

    /// Whether a click on the control at `frame` of `host` opens its menu.
    static func opens(_ frame: NSRect, in host: NSView) throws -> Bool {
        try titles(of: frame, in: host) != nil
    }

    private static func open(
        _ frame: NSRect,
        in host: NSView
    ) throws -> [NSAccessibilityElement]? {
        try HostedInput.click(
            at: NSPoint(x: frame.midX, y: frame.midY),
            in: host
        )
        return OpenMenu.lines()
    }

    /// Close the open menu with Escape, which the menu reads from the
    /// application's events as a person's key press arrives.
    static func close() throws {
        guard
            let panel = NSApp.windows.first(where: {
                $0.contentView?.accessibilityRole() == .menu
            })
        else { return }
        try HostedInput.dispatch(.escape, in: panel)
    }
}
