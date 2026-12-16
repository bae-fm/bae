import AppKit
import BaeKitServices
import BaeKitStore
import FakeCore

@testable import BaeKitViews
@testable import ShotsHarness

/// The one way an interaction test counts the work of the views: core's
/// answers reach the app one at a time, so the interaction counts the same
/// work on every run, and the test fails when its app loses activation during
/// the count (spec 11.5).
enum CountedInteraction {
    /// Starts `counter`'s count, holds the answers of `core`'s reads, runs
    /// `body`, which performs the interaction and waits for the app to
    /// settle, and returns what it returns. `core` is the open library's
    /// service, nil where the window reads fixtures, which have no answers to
    /// hold. Throws when the app lost activation while `body` ran.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        core: BaeKitServices.AppService?,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        // The person's input lands in the active app, so the app is active
        // before the count starts.
        try await activate()
        let held = core?.requiredHeldAnswers
        held?.hold()
        defer { held?.stopHolding() }
        return try await FakeCountedInteraction.run(
            interaction,
            watching: { ActivationLoss() },
            start: { counter.startInteraction() },
            body
        )
    }
}

extension CountedInteraction {
    /// Starts `counter`'s count, runs `body`, which performs the interaction
    /// and waits for the app to settle over a fake core
    /// (`Wait.untilSettled(window:fake:)`), and returns what it returns, as
    /// `run(_:counter:core:_:)` does over the started bae's library. Throws
    /// when the app lost activation while `body` ran.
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

extension BaeKitServices.AppService {
    /// The holder of this service's answers. A service a test counts with
    /// always carries one, so its absence stops the test.
    var requiredHeldAnswers: HeldAnswers {
        guard let held = heldAnswers else {
            preconditionFailure(
                "the service a test counts with has no holder of answers"
            )
        }
        return held
    }
}
