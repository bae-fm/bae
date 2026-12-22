import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// `Wait.untilSettled` over a window that a test moves onto the display.
@MainActor
@Suite("Wait.untilSettled")
struct WaitUntilSettledTests {
    /// AppKit gives the moved window a screen at once, and takes the screen of
    /// an empty window away when it handles the window server's notice of the
    /// move. The wait begins with that notice in the app's queue, as it does
    /// on a busy Mac.
    @Test(
        "a window moved onto the display settles, whatever its size",
        arguments: [
            NSSize(width: 0, height: 600), NSSize(width: 900, height: 600),
        ]
    )
    func movedWindowSettles(size: NSSize) async throws {
        try await GridHost.alone {
            let host = NSHostingView(rootView: Color.clear)
            host.sizingOptions = []
            let right = try #require(NSScreen.screens.map(\.frame.maxX).max())
            let window = NSWindow(
                contentRect: NSRect(
                    origin: NSPoint(x: right + 1_000, y: 0),
                    size: size
                ),
                styleMask: .borderless,
                backing: .buffered,
                defer: false
            )
            window.isReleasedWhenClosed = false
            window.animationBehavior = .none
            window.contentView = host
            window.orderFront(nil)
            defer { window.close() }
            try await Wait.untilSettled(window: window, core: nil)

            try AppHostedWindow.putOnDisplay(window)
            try #require(window.screen != nil)
            let notice = NSApp.nextEvent(
                matching: .appKitDefined,
                until: .now + 5,
                inMode: .default,
                dequeue: false
            )
            try #require(notice?.subtype == .windowMoved)
            try await Wait.untilSettled(window: window, core: nil)
        }
    }
}
