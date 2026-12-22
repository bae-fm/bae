import BaeKit
import BaeKitStore

/// Owns the one graceful shutdown allowed for an open library. Close and Quit
/// may both wait for it, but neither can replace it or run it twice. The
/// shutdown gives every waiter its failure, none when it succeeded.
@MainActor
final class LibraryShutdownCoordinator<Owner: AnyObject> {
    struct Attempt {
        let task: Task<DisplayError?, Never>
        let started: Bool
    }

    private struct PendingShutdown {
        let owner: Owner
        let task: Task<DisplayError?, Never>
    }

    private var pending: PendingShutdown?

    func begin(
        for owner: Owner,
        counting unanswered: UnansweredCount?,
        operation: @MainActor @escaping () async -> DisplayError?
    ) -> Attempt {
        if let pending {
            precondition(
                pending.owner === owner,
                "a different library cannot replace an active shutdown"
            )
            return Attempt(task: pending.task, started: false)
        }

        let sent = UnansweredCommand.pressed(counting: unanswered)
        let task = Task { @MainActor in await sent.run(operation) }
        pending = PendingShutdown(owner: owner, task: task)
        return Attempt(task: task, started: true)
    }

    func hasPendingShutdown(for owner: Owner) -> Bool {
        pending?.owner === owner
    }

    func finish(for owner: Owner) {
        guard pending?.owner === owner else { return }
        pending = nil
    }
}
