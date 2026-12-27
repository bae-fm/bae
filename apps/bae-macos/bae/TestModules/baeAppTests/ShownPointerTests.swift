import SwiftUI
import Testing

@testable import baeAppTestSupport
@testable import baeTestSupport

/// A test's hover reaches its view while the Mac's pointer is hidden
/// (`ShownPointer`).
@MainActor
@Suite("Hover while the pointer is hidden")
struct ShownPointerTests {
    /// AppKit hides the pointer as a letter reaches a text field of the active
    /// app, and shows it again once the app is no longer active, so the hover
    /// comes while the window is key.
    @Test("a hover after typing reaches the view")
    func aHoverAfterTypingReachesTheView() async throws {
        let size = NSSize(width: 200, height: 100)
        var hovering = false
        try await SnapshotTestSupport.withHostedWindow(
            VStack(spacing: 0) {
                TextField(text: .constant("")) { Text(verbatim: "Name") }
                Color.clear
                    .contentShape(Rectangle())
                    .onHover { hovering = $0 }
            }
            .frame(width: size.width, height: size.height),
            size: size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try await SnapshotTestSupport.withKeyWindow(
                window,
                settle: { try await SnapshotTestSupport.settle(host) }
            ) {
                HostedInput.selectNextKey(in: window)
                try #require(window.firstResponder is NSTextView)
                try HostedInput.type("a", in: window)
                try HostedInput.hover(
                    at: NSPoint(x: size.width / 2, y: 20),
                    in: host,
                    of: window
                )
                try await SnapshotTestSupport.settle(host)
                #expect(hovering)
            }
        }
    }
}
