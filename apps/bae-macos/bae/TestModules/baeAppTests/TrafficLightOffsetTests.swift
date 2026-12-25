import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport

/// Where `TrafficLightOffset` puts a window's close, minimize and zoom
/// buttons: their usual place, moved by the offset away from the window's
/// edge at their side, as the window opens and after it is resized.
@MainActor
@Suite("TrafficLightOffset")
struct TrafficLightOffsetTests {
    @Test(
        "the buttons sit the offset away from their usual place",
        arguments: LayoutDirection.allCases
    )
    func buttonsMoveByTheOffset(titleBar: LayoutDirection) async throws {
        let usual = try Self.window(hosting: Color.clear, titleBar: titleBar)
        let offset = try Self.window(
            hosting: Color.clear.modifier(
                TrafficLightOffset(xOffset: Self.xOffset, yOffset: Self.yOffset)
            ),
            titleBar: titleBar
        )
        defer {
            usual.close()
            offset.close()
        }

        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset)
                == Self.movedOrigins(
                    Self.buttonOrigins(in: usual),
                    titleBar: titleBar
                )
        }
    }

    @Test(
        "a resized window keeps the buttons the offset away",
        arguments: LayoutDirection.allCases
    )
    func buttonsStayAfterResize(titleBar: LayoutDirection) async throws {
        let usual = try Self.window(hosting: Color.clear, titleBar: titleBar)
        let offset = try Self.window(
            hosting: Color.clear.modifier(
                TrafficLightOffset(xOffset: Self.xOffset, yOffset: Self.yOffset)
            ),
            titleBar: titleBar
        )
        defer {
            usual.close()
            offset.close()
        }
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset)
                == Self.movedOrigins(
                    Self.buttonOrigins(in: usual),
                    titleBar: titleBar
                )
        }

        for window in [usual, offset] {
            window.setContentSize(CGSize(width: 1_000, height: 640))
            Self.layOut(window)
        }
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset)
                == Self.movedOrigins(
                    Self.buttonOrigins(in: usual),
                    titleBar: titleBar
                )
        }
    }

    @Test("buttons AppKit puts back are moved again, once")
    func buttonsAreMovedAgainAfterAppKitPutsThemBack() async throws {
        let usual = try Self.window(hosting: Color.clear)
        let offset = try Self.window(
            hosting: Color.clear.modifier(
                TrafficLightOffset(xOffset: Self.xOffset, yOffset: Self.yOffset)
            )
        )
        defer {
            usual.close()
            offset.close()
        }
        let expected = Self.movedOrigins(
            try Self.buttonOrigins(in: usual),
            titleBar: .leftToRight
        )
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset) == expected
        }

        // AppKit lays the title bar out again as the window becomes key or
        // updates, which puts each button back at its usual place.
        for type: NSWindow.ButtonType in [
            .closeButton, .miniaturizeButton, .zoomButton,
        ] {
            let button = try #require(offset.standardWindowButton(type))
            let usualOrigin = try #require(usual.standardWindowButton(type))
                .frame.origin
            button.setFrameOrigin(usualOrigin)
        }
        offset.update()
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset) == expected
        }

        // Nothing put them back, so another update leaves them where they are.
        offset.update()
        offset.update()
        #expect(try Self.buttonOrigins(in: offset) == expected)
    }

    @Test(
        "the buttons return to their usual place when the view leaves",
        arguments: LayoutDirection.allCases
    )
    func buttonsReturnWhenTheViewLeaves(
        titleBar: LayoutDirection
    ) async throws {
        let usual = try Self.window(hosting: Color.clear, titleBar: titleBar)
        let offset = try Self.window(
            hosting: Color.clear.modifier(
                TrafficLightOffset(xOffset: Self.xOffset, yOffset: Self.yOffset)
            ),
            titleBar: titleBar
        )
        defer {
            usual.close()
            offset.close()
        }
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset)
                == Self.movedOrigins(
                    Self.buttonOrigins(in: usual),
                    titleBar: titleBar
                )
        }

        offset.contentView = NSHostingView(rootView: Color.clear)
        let expected = try Self.buttonOrigins(in: usual)
        try await Wait.untilLaidOut(try #require(offset.contentView)) {
            try Self.buttonOrigins(in: offset) == expected
        }
    }

    private static let xOffset: CGFloat = 6
    private static let yOffset: CGFloat = 7

    /// A window with the main window's hidden title bar hosting `view`, laid
    /// out but never ordered in, so nothing shows on the screen. Its buttons
    /// are at the side that `titleBar` starts from.
    private static func window<V: View>(
        hosting view: V,
        titleBar: LayoutDirection = .leftToRight
    ) throws -> NSWindow {
        let window = NSWindow.offScreen(
            titleBar: titleBar,
            styleMask: [.titled, .closable, .miniaturizable, .resizable]
        )
        window.showOnlyWindowButtons()
        window.contentView = NSHostingView(rootView: view)
        layOut(window)
        let close = try #require(window.standardWindowButton(.closeButton))
        try #require(
            (close.frame.midX > window.frame.width / 2)
                == (titleBar == .rightToLeft)
        )
        return window
    }

    /// Lay out the whole window, title bar included.
    private static func layOut(_ window: NSWindow) {
        window.contentView?.superview?.layoutSubtreeIfNeeded()
    }

    private static func buttonOrigins(in window: NSWindow) throws -> [CGPoint] {
        layOut(window)
        let buttons: [NSWindow.ButtonType] = [
            .closeButton, .miniaturizeButton, .zoomButton,
        ]
        return try buttons.map {
            try #require(window.standardWindowButton($0)).frame.origin
        }
    }

    private static func movedOrigins(
        _ origins: [CGPoint],
        titleBar: LayoutDirection
    ) -> [CGPoint] {
        let inward = titleBar == .rightToLeft ? -xOffset : xOffset
        return origins.map { CGPoint(x: $0.x + inward, y: $0.y - yOffset) }
    }
}
