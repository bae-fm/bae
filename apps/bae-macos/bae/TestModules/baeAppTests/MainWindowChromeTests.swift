import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// The primary window's size limits, which it takes from what it shows: the
/// library's, or a setup screen's fixed size.
@MainActor
@Suite("MainWindowChrome")
struct MainWindowChromeTests {
    @Test("the library's window keeps its minimum size and has no maximum")
    func libraryLimits() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: Self.windowSize,
            sizing: []
        ) { window, _ in
            MainWindowLimits.library.apply(to: window)

            let unbounded = CGFloat.greatestFiniteMagnitude
            #expect(window.contentMinSize == MainWindow.minSize)
            #expect(window.contentMaxSize.width >= unbounded)
            #expect(window.contentMaxSize.height >= unbounded)
            #expect(Self.contentSize(of: window) == Self.windowSize)
        }
    }

    @Test("a window under the library's minimum grows to it")
    func libraryGrowsToItsMinimum() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: WelcomeWindow.size,
            sizing: []
        ) { window, _ in
            MainWindowLimits.library.apply(to: window)

            #expect(Self.contentSize(of: window) == MainWindow.minSize)
        }
    }

    @Test("a setup screen fixes the window at its size, top left kept")
    func setupScreenFixesTheSize() async throws {
        try await SnapshotTestSupport.withHostedWindow(
            Color.clear,
            size: Self.windowSize,
            sizing: []
        ) { window, _ in
            let topLeft = CGPoint(x: window.frame.minX, y: window.frame.maxY)

            MainWindowLimits.fixed(WelcomeWindow.size).apply(to: window)

            #expect(window.contentMinSize == WelcomeWindow.size)
            #expect(window.contentMaxSize == WelcomeWindow.size)
            #expect(Self.contentSize(of: window) == WelcomeWindow.size)
            #expect(
                CGPoint(x: window.frame.minX, y: window.frame.maxY) == topLeft
            )
        }
    }

    private static let windowSize = CGSize(width: 1_100, height: 700)

    private static func contentSize(of window: NSWindow) -> CGSize {
        window.contentRect(forFrameRect: window.frame).size
    }
}
