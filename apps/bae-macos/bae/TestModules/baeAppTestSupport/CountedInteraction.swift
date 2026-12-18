import AppKit

@testable import BaeKitViews

/// Counts the views' work and fails if the app loses activation.
enum CountedInteraction {
    /// Counts the interaction and the work that it starts before settling,
    /// in the active app. `body` performs the interaction and waits for the
    /// app to settle. Throws when the app lost activation while `body` ran.
    ///
    /// When another app holds the Mac's foreground as the count begins, the
    /// count activates the app and waits with `settle` first: the windows
    /// draw again as those of the active app, and that work is the
    /// activation's, not the interaction's.
    @MainActor
    static func run<Result>(
        _ interaction: String,
        counter: ViewWorkCounter,
        settle: @MainActor () async throws -> Void,
        body: @MainActor () async throws -> Result
    ) async throws -> Result {
        if !NSApp.isActive {
            let front = NSWorkspace.shared.frontmostApplication
            try await ForegroundTest.activate()
            try await settle()
            print(
                "\(front?.localizedName ?? "Another app") (pid \(front?.processIdentifier ?? 0)) was active as the count of \(interaction) began; the count activated bae and waited for it to settle first."
            )
        }
        let watch = ActivationLoss()
        defer { watch.stop() }
        counter.startInteraction()
        let result = try await body()
        try watch.requireKept(during: interaction)
        return result
    }
}
