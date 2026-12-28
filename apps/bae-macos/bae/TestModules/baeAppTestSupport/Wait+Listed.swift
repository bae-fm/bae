import AppKit

@testable import ShotsHarness

extension Wait {
    /// Returns once the accessibility API lists `window`, which the caller
    /// has ordered in, so that a test can read the window from its first
    /// step on.
    ///
    /// The API lists a window from when the window server has taken its
    /// order, which on a busy Mac comes well after AppKit's call returns, and
    /// the window server tells nothing of when that is. AppKit's own notices,
    /// `AXWindowCreated` among them, can come before it, so the wait reads the
    /// list at once and at each frame of the leased display, in a pool of its
    /// own. It throws why the API does not list the window when the hang
    /// guard ends it.
    @MainActor
    static func untilListed(
        _ window: NSWindow,
        file: StaticString = #filePath,
        line: UInt = #line
    ) async throws {
        var unlisted: AccessibilityTree.ReadError?
        var failure: (any Error)?
        do {
            try await until(
                atFramesOf: LeasedDisplay.screen(),
                by: ContinuousClock.now.advanced(by: HangGuard.duration),
                file: file,
                line: line
            ) {
                autoreleasepool {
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
                        default: failure = error
                        }
                    }
                    catch { failure = error }
                    return true
                }
            }
        }
        catch let timedOut as TimedOut {
            throw unlisted ?? timedOut
        }
        if let failure { throw failure }
    }
}
