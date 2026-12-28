import BaeKitStore
import Observation

/// An unpin from the album's page, from when it starts until core answers it.
/// The album's More menu alone reads whether one runs, and offers no Unpin
/// meanwhile, so the start and the end of one redraw the menu and not the page
/// around it.
@MainActor
@Observable
final class PendingUnpin {
    private(set) var isRunning = false

    /// Runs `unpin`, counted in `unanswered` from now until it returns.
    func run(counting unanswered: UnansweredCount?, unpin: @escaping () async -> Void) {
        isRunning = true
        UnansweredCommand.task(counting: unanswered) {
            defer { self.isRunning = false }
            await unpin()
        }
    }
}
