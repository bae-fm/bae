@testable import BaeKitViews

/// Counts the views' work and fails if the app loses activation.
enum CountedInteraction {
    /// Makes the app active, then counts the interaction and the work that it
    /// starts before settling. `body` performs the interaction and waits for
    /// the app to settle. Throws when the app lost activation while `body`
    /// ran.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        try await ForegroundTest.activate()
        let watch = ActivationLoss()
        defer { watch.stop() }
        counter.startInteraction()
        let result = try await body()
        try watch.requireKept(during: interaction)
        return result
    }
}
