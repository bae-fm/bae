import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

extension GridWindow {
    /// Opens the Credits of the track whose row is at `point`, from its menu.
    func openCredits(at point: CGPoint) async throws {
        try rightClick(at: point)
        try await chooseInMenu("Credits")
        try await settled("the Credits popover to open") {
            creditsPopover != nil
        }
    }

    /// Closes the open Credits and opens them again, in a popover the test
    /// can read: the tree of the first popover that a test asks for its
    /// elements lists no text, and the tree of one opened after that lists
    /// all of it. VoiceOver asks before a popover opens.
    func reopenCredits(at point: CGPoint) async throws {
        _ = try AccessibilityTree.layerNodes(in: try #require(creditsPopover))
        try key(.escape)
        try await settled("the Credits popover to close") {
            creditsPopover == nil
        }
        try await openCredits(at: point)
    }

    var creditsPopover: NSWindow? {
        window.childWindows?
            .first { $0 is NSPanel && $0.isVisible && $0.frame.width > 0 }
    }
}
