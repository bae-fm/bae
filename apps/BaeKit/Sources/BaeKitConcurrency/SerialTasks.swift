/// Runs pieces of work one at a time, in the order they are asked for: each
/// starts once the one before it has ended. Cancelling a piece's task leaves
/// the order as it is: the piece still takes its turn, and sees that it is
/// cancelled.
@MainActor
public final class SerialTasks {
    /// Ends when the last piece of work asked for has.
    private var last: Task<Void, Never>?

    public nonisolated init() {}

    /// Run `work` after the work asked for before it has ended.
    @discardableResult
    public func enqueue<Value: Sendable>(
        _ work: @escaping @MainActor () async -> Value
    ) -> Task<Value, Never> {
        let previous = last
        let task = Task { @MainActor in
            await previous?.value
            return await work()
        }
        last = Task { _ = await task.value }
        return task
    }
}
