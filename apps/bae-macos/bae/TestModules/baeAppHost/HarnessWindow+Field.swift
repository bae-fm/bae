import AppKit

@testable import ShotsHarness
@testable import baeAppTestSupport

extension HarnessWindow {
    /// Whether the field named `name` shows `value`, in `shown` or else in
    /// the run's own window.
    func field(
        _ name: String,
        shows value: String,
        in shown: NSWindow? = nil
    ) throws -> Bool {
        try AccessibilityTree.layerNodes(in: shown ?? window)
            .contains { node in
                guard case .text(let text) = node.value else { return false }
                return names(node).contains(name) && text == value
            }
    }
}
