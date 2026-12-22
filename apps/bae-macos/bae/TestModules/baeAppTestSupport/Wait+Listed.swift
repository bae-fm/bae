import AppKit

@testable import ShotsHarness

extension Wait {
    /// Returns once the accessibility API lists `window`, which the caller
    /// has ordered in, so that a test can read the window from its first
    /// step on.
    ///
    /// The API lists a window from when the window server has taken its
    /// order, which on a busy Mac comes well after AppKit's call returns.
    /// AppKit's own notices, `AXWindowCreated` among them, can come before
    /// that, so the wait reads the list at once and at each idle of the main
    /// run loop. It throws why the API does not list the window when the
    /// hang guard ends it.
    @MainActor
    static func untilListed(
        _ window: NSWindow,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        var unlisted: AccessibilityTree.ReadError?
        do {
            try await untilIdle(
                before: ContinuousClock.now.advanced(by: HangGuard.duration),
                file: file,
                line: line
            ) {
                do {
                    _ = try AccessibilityTree.listedWindow(
                        window,
                        subject: "the opened window"
                    )
                    return true
                }
                catch let error as AccessibilityTree.ReadError {
                    switch error {
                    case .listsNoWindow, .windowNotListed:
                        unlisted = error
                        return false
                    default: throw error
                    }
                }
            }
        }
        catch let timedOut as TimedOut {
            throw unlisted ?? timedOut
        }
    }
}
