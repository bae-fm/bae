import AppKit
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

extension NSWindow {
    /// The frame of the element of the window that names or reads `words`
    /// first.
    @MainActor
    func elementFrame(_ words: String) throws -> CGRect {
        let node = try AccessibilityTree.read(of: self, subject: "the window")
            .nodes
            .first { node in
                node.namesAndValueWords.contains { $0.hasPrefix(words) }
            }
        return try #require(node, "the window shows no \(words)").frame
    }
}
