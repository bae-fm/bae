import AppKit

@testable import ShotsHarness
@testable import baeTestSupport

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

    /// What has the keyboard focus after each of `steps` presses of Tab, as
    /// `focusedControls` reads it.
    static func tabWalk(
        in window: NSWindow,
        host: NSView,
        steps: Int,
        subject: String
    ) async throws -> [[String]] {
        var walk: [[String]] = []
        for _ in 0..<steps {
            HostedInput.selectNextKey(in: window)
            try await SnapshotTestSupport.settle(host)
            walk.append(try focusedControls(in: window, subject: subject))
        }
        return walk
    }
}
