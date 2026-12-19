import AppKit
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport

extension HarnessWindow {
    /// Clicks an album page's Details button, `details`, and waits for its
    /// sheet to show the work titled `work`.
    func openDetails(
        from details: AccessibilityTree.Node,
        showing work: String
    ) async throws {
        // The sheet takes the Mac's key focus, in the case's key focus scope.
        try await focus()
        try click(centerOf: details)
        try await settled("the Details sheet to show the work") {
            guard let sheet = window.attachedSheet else { return false }
            return try layerWords(in: sheet).contains { $0.contains(work) }
        }
    }
}
