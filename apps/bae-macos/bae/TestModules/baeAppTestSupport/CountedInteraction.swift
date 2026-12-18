import AppKit

@testable import BaeKitViews

/// Counts the views' work and fails if the app's activation changes.
enum CountedInteraction {
    /// Counts the interaction and the work that it starts before settling.
    /// `body` performs the interaction and waits for the app to settle.
    /// Throws when the app's activation changed while `body` ran.
    ///
    /// During a foreground turn the count runs in the active app: when
    /// another app holds the Mac's foreground as the count begins, the count
    /// activates the app and waits with `settle` first, since the windows
    /// draw again as those of the active app, and that work is the
    /// activation's, not the interaction's. Outside a turn the count runs in
    /// the inactive app, which no other run's turn changes.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        settle: @MainActor () async throws -> Void,
        body: @MainActor () async throws -> Result
    ) async throws -> Result {
        if KeyFocusCheck.turnHeld, !NSApp.isActive {
            try await ForegroundTest.activate()
            try await settle()
        }
        let watch = ActivationChange()
        defer { watch.stop() }
        counter.startInteraction()
        let result = try await body()
        try watch.requireKept(during: interaction)
        return result
    }
}
