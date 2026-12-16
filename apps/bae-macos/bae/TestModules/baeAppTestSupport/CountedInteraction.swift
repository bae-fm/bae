import FakeCore

@testable import BaeKitViews

/// Counts the views' work and fails if the app loses activation.
enum CountedInteraction {
    /// Counts the interaction and the work that it starts before settling.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        try await ForegroundTest.activate()
        return try await FakeCountedInteraction.run(
            interaction,
            watching: { ActivationLoss() },
            start: { counter.startInteraction() },
            body
        )
    }
}
