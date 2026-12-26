import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// `Wait.untilSettled` over a window that a test moves on the display.
@MainActor
@Suite("Wait.untilSettled")
struct WaitUntilSettledTests {
    /// AppKit gives the moved window a screen at once, and takes the screen of
    /// an empty window away when it handles the window server's notice of the
    /// move. The wait begins with that notice in the app's queue, as it does
    /// on a busy Mac.
    @Test(
        "a window moved on the display settles, whatever its size",
        arguments: [
            NSSize(width: 0, height: 600), NSSize(width: 900, height: 600),
        ]
    )
    func movedWindowSettles(size: NSSize) async throws {
        try await GridHost.alone {
            let window = try Self.shownWindow(size: size)
            defer { window.close() }
            try await Wait.untilSettled(window: window, core: nil)

            try LeasedDisplay.put(window, at: .topLeft)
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

    enum Leaving: CaseIterable { case orderedOut, emptied }

    @Test(
        "a window that leaves its display during the wait settles",
        arguments: Leaving.allCases
    )
    func windowLeavingItsDisplaySettles(leaving: Leaving) async throws {
        try await GridHost.alone {
            let window = try Self.shownWindow(
                size: NSSize(width: 900, height: 600)
            )
            defer { window.close() }
            try await Wait.untilSettled(window: window, core: nil)

            // Runs once the wait has suspended for its frame.
            Task {
                switch leaving {
                case .orderedOut: window.orderOut(nil)
                case .emptied: window.setContentSize(.zero)
                }
            }
            try await Wait.untilSettled(window: window, core: nil)
            #expect(!window.isVisible || window.frame.isEmpty)
        }
    }

    private static func shownWindow(size: NSSize) throws -> NSWindow {
        let host = NSHostingView(rootView: Color.clear)
        host.sizingOptions = []
        let window = NSWindow(
            contentRect: NSRect(origin: .zero, size: size),
            styleMask: .borderless,
            backing: .buffered,
            defer: false
        )
        window.isReleasedWhenClosed = false
        window.animationBehavior = .none
        window.contentView = host
        try LeasedDisplay.put(window)
        window.orderFront(nil)
        return window
    }
}
