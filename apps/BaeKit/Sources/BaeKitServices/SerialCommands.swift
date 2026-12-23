import BaeKitConcurrency
import BaeKitStore

/// Commands sent one at a time, in the order the person asked for them. A
/// command that waits its turn is part of the one before it: the two count
/// once, from the first press until the last command ends, and not while a call
/// of either waits in a fake core, since the later one can do nothing until
/// that answer comes. So a command that asks for work here from a task it
/// counts in stops counting on its own until that work ends.
@MainActor
public final class SerialCommands {
    private let tasks = SerialTasks()
    /// What the commands that have not ended count as.
    private weak var command: UnansweredCommand?

    public nonisolated init() {}

    /// `enqueue` of work that may fail: returns once `work` has ended with
    /// what it returned, or throws what it threw.
    public func perform<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async throws -> Value
    ) async throws -> Value {
        try await enqueue(counting: unanswered) {
            () async -> Result<Value, any Error> in
            do { return .success(try await work()) }
            catch { return .failure(error) }
        }
        .value.get()
    }

    /// Run `work` after the work asked for before it has ended, counting it in
    /// `unanswered` from now.
    @discardableResult
    public func enqueue<Value: Sendable>(
        counting unanswered: UnansweredCount?,
        _ work: @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        let command = command ?? .pressed(counting: unanswered)
        self.command = command
        #if DEBUG
            // The command that asks, when it is another one, waits for the
            // turn, which `command` counts.
            let asking =
                UnansweredCommand.current === command
                ? nil : UnansweredCommand.current
            asking?.changeWaits(by: 1)
        #endif
        return tasks.enqueue {
            let value = await command.run(work)
            #if DEBUG
                asking?.changeWaits(by: -1)
            #endif
            return value
        }
    }
}
