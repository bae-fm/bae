import BaeKitConcurrency
import BaeKitStore

extension CancellableTaskSlot {
    /// Cancel the run in flight and start `operation` in its place, as a
    /// command that counts in `unanswered` until it ends.
    public func replace(
        counting unanswered: UnansweredCount?,
        _ operation: @escaping @MainActor () async -> Void
    ) {
        replace(
            starting: { UnansweredCommand.task(counting: unanswered, $0) },
            operation
        )
    }

    /// Cancel the run in flight, await `work`, and deliver its result on the
    /// main actor, as a command that counts in `unanswered` until the result
    /// is delivered.
    public func replace<T: Sendable>(
        _ label: String,
        counting unanswered: UnansweredCount?,
        work: @escaping @MainActor @Sendable () async throws -> T,
        onSuccess: @escaping @MainActor (T) -> Void,
        onError: @escaping @MainActor (Error) -> Void,
        onFinish: @escaping @MainActor () -> Void = {}
    ) {
        replace(
            label,
            starting: { UnansweredCommand.task(counting: unanswered, $0) },
            work: work,
            onSuccess: onSuccess,
            onError: onError,
            onFinish: onFinish
        )
    }
}
