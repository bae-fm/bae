import BaeKitConcurrency
import BaeKitStore

/// Commands sent one at a time, in the order the person asked for them. A
/// command that waits its turn is part of the one before it: the two count
/// once, from the first press until the last command ends, and not while a call
/// of either waits in a fake core, since the later one can do nothing until
/// that answer comes.
@MainActor
public final class SerialCommands {
    private let tasks = SerialTasks()
    /// What the commands that have not ended count as.
    private weak var command: UnansweredCommand?

    public nonisolated init() {}

    /// Run `work` after the work asked for before it has ended, counting it in
    /// `unanswered` from now.
    @discardableResult
    public func enqueue(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        let command = command ?? .pressed(counting: unanswered)
        self.command = command
        return tasks.enqueue { await command.run(work) }
    }
}
