import BaeKit
import BaeKitStore

/// Run a command nobody waits on, and show why it failed: a cancellation has
/// nothing to show.
func answerCommand(
    _ show: @escaping @MainActor @Sendable (DisplayError) -> Void,
    _ command: @escaping @Sendable () async throws -> Void
) {
    answerCommand(show, command, confirm: { _ in })
}

/// Run a command nobody waits on, confirm what it answered, and show why it
/// failed: a cancellation has nothing to show.
func answerCommand<Answer: Sendable>(
    _ show: @escaping @MainActor @Sendable (DisplayError) -> Void,
    _ command: @escaping @Sendable () async throws -> Answer,
    confirm: @escaping @MainActor @Sendable (Answer) -> Void
) {
    let sent = UnansweredCommand()
    Task { @MainActor in
        defer { withExtendedLifetime(sent) {} }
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
