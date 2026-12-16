import AppKit
import FakeCore

@testable import BaeKitViews
@testable import ShotsHarness

/// Counts the views' work and fails if the app loses activation.
enum CountedInteraction {
    /// Counts the interaction and the work that it starts before settling.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        try await activate()
        return try await FakeCountedInteraction.run(
            interaction,
            watching: { ActivationLoss() },
            start: { counter.startInteraction() },
            body
        )
    }

    @MainActor
    private static func activate() async throws {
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
}
