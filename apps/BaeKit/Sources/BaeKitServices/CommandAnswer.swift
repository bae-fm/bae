import BaeKit
import BaeKitStore

/// Run a command nobody waits on, counted in `unanswered` until it ends, and
/// show why it failed: a cancellation has nothing to show.
func answerCommand(
    _ show: @escaping @MainActor @Sendable (DisplayError) -> Void,
    counting unanswered: UnansweredCount?,
    _ command: @escaping @Sendable () async throws -> Void
) {
    answerCommand(show, counting: unanswered, command, confirm: { _ in })
}

/// Run a command nobody waits on, counted in `unanswered` until it ends,
/// confirm what it answered, and show why it failed: a cancellation has
/// nothing to show.
func answerCommand<Answer: Sendable>(
    _ show: @escaping @MainActor @Sendable (DisplayError) -> Void,
    counting unanswered: UnansweredCount?,
    _ command: @escaping @Sendable () async throws -> Answer,
    confirm: @escaping @MainActor @Sendable (Answer) -> Void
) {
    UnansweredCommand.task(counting: unanswered) {
        do {
            confirm(try await command())
        }
        catch {
            if let shown = DisplayError(error) {
                show(shown)
            }
        }
    }
}
