@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport

extension HarnessWindow {
    /// Whether the window's field named `name` shows `value`.
    func field(_ name: String, shows value: String) throws -> Bool {
        try AccessibilityTree.layerNodes(in: window)
            .contains { node in
                guard case .text(let text) = node.value else { return false }
                return names(node).contains(name) && text == value
            }
    }
}
