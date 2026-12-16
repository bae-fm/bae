import AppKit
import HostForeground
import Testing

@testable import ShotsHarness

/// A Mac test that activates its own window outside the grid and settings
/// harnesses. Parameterized tests reserve the foreground per case.
struct ForegroundTest: TestTrait, TestScoping {
    @MainActor
    static var host: HostForeground?
    @TaskLocal
    private static var reserved = false

    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        try await Self.run(function)
    }

    func scopeProvider(for test: Test, testCase: Test.Case?) -> Self? {
        testCase == nil ? nil : self
    }

    /// The accessory app needs a window on its display to activate.
    /// The test reserves the turn before opening that window.
    @MainActor
    static func activate() async throws {
        try requireTurn()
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

    private static func requireTurn() throws {
        try #require(
            reserved,
            "An interaction that activates bae needs a foreground turn."
        )
    }

    nonisolated(nonsending) static func run<Result>(
        _ body: nonisolated(nonsending) () async throws -> Result
    ) async throws -> Result {
        let registered = await host
        let foreground = try #require(
            registered,
            "The Mac test host did not register."
        )
        try await foreground.acquire()
        let result: Result
        do {
            result = try await $reserved.withValue(true, operation: body)
        }
        catch {
            let testError = error
            do {
                try await foreground.release()
            }
            catch {
                Issue.record(
                    error,
                    "The runner could not release the Mac foreground."
                )
            }
            throw testError
        }
        try await foreground.release()
        return result
    }
}

extension Trait where Self == ForegroundTest {
    static var foreground: Self { Self() }
}
