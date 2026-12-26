import AppKit

@testable import ShotsHarness

@MainActor
extension AccessibilityTree {
    /// What has the keyboard focus in `window`, which a failed read names
    /// `subject`: each element's role and name, `unnamed` for an element with
    /// none.
    static func focusedControls(
        in window: NSWindow,
        subject: String
    ) throws -> [String] {
        try read(of: window, subject: subject).nodes
            .filter { $0.focused == true }
            .map { "\($0.role) \($0.controlName ?? "unnamed")" }
    }
}
