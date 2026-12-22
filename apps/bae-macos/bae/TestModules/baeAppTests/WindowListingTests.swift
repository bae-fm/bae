import AppKit
import SwiftUI
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What the accessibility API lists of a window as a test opens it.
@MainActor
@Suite("The listing of a window that opens")
struct WindowListingTests {
    /// The window server can take the order of a window well after AppKit
    /// gives it, as it does on a busy Mac, and the accessibility API lists
    /// the window from then on.
    @Test("a window ordered in late can be read once it is open")
    func lateWindowIsListed() async throws {
        try await GridHost.alone {
            let window = LateWindow(
                contentRect: NSRect(x: 0, y: 0, width: 600, height: 400),
                styleMask: .borderless,
                backing: .buffered,
                defer: false
            )
            window.isReleasedWhenClosed = false
            window.contentView = NSHostingView(rootView: Text("Words"))
            defer { window.close() }
            try await HarnessWindow.show(window)
            let tree = try AccessibilityTree.read(
                of: window,
                subject: "the late window"
            )
            #expect(tree.nodes.contains { $0.textWords == "Words" })
        }
    }
}

/// A window whose order in reaches the window server a turn of the main run
/// loop after the call.
private final class LateWindow: NSWindow {
    override func orderFront(_ sender: Any?) {
        Task { orderNow() }
    }

    private func orderNow() { super.orderFront(nil) }
}
