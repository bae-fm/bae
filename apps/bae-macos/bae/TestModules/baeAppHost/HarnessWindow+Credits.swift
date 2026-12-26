import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport

extension HarnessWindow {
    /// Opens the Credits of the track whose row is at `point`, from its menu.
    func openCredits(at point: CGPoint) async throws {
        try rightClick(at: point)
        try await chooseInMenu("Credits")
        try await settled("the Credits popover to open") {
            popover != nil
        }
    }

    /// Closes the open Credits and opens those of the row at `point`, in a
    /// popover the test can read: the tree of the first popover that a test asks for its
    /// elements lists no text, and the tree of one opened after that lists
    /// all of it. VoiceOver asks before a popover opens.
    func reopenCredits(at point: CGPoint) async throws {
        _ = try AccessibilityTree.layerNodes(in: try #require(popover))
        try key(.escape)
        try await settled("the Credits popover to close") {
            popover == nil
        }
        try await openCredits(at: point)
    }
}
