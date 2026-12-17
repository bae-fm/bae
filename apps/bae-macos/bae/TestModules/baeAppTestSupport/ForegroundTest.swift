import AppKit
import HostForeground
import Testing

@testable import ShotsHarness

/// A Mac test that activates its own window outside the grid and settings
/// harnesses. Parameterized tests reserve the foreground per case.
struct ForegroundTest: TestTrait, TestScoping {
    let session: @MainActor @Sendable () -> HostForeground

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        try await Self.run(using: session(), function)
    }

    func scopeProvider(for test: Test, testCase: Test.Case?) -> Self? {
        testCase == nil ? nil : self
    }

    /// The accessory app needs a window on its display to activate.
    /// The test reserves the turn before opening that window.
    @MainActor
    static func activate() async throws {
        guard !NSApp.isActive else { return }
        NSApp.activate(ignoringOtherApps: true)
        try await Wait.until(
            notices: [
                Wait.Notice(
                    NSApplication.didBecomeActiveNotification,
                    of: NSApp
                )
            ],
            by: ContinuousClock.now.advanced(by: .seconds(5))
        ) {
            NSApp.isActive
        }
    }

    nonisolated(nonsending) static func run<Result>(
        using session: HostForeground,
        _ body: nonisolated(nonsending) () async throws -> Result
    ) async throws -> Result {
        let turn = try await session.acquire()
        let result: Result
        do {
            result = try await body()
        }
        catch {
            let testError = error
            do {
                try await turn.release()
            }
            catch {
                Issue.record(
                    error,
                    "The runner could not release the Mac foreground."
                )
            }
            throw testError
        }
        try await turn.release()
        return result
    }
}
