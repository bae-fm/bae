import BaeKit
import BaeKitConcurrency
import BaeKitStore
import OSLog

private let logger = Logger.bae("CancellableTaskSlot")

extension CancellableTaskSlot {
    /// Cancel the run in flight and start `operation` in its place, as a
    /// command that counts in `unanswered` until it ends. Returns the
    /// command's task.
    @discardableResult
    public func replace(
        counting unanswered: UnansweredCount?,
        _ operation: @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        replace(
            starting: { UnansweredCommand.task(counting: unanswered, $0) },
            operation
        )
    }

    /// Cancel the run in flight and start `command` in its place, as a command
    /// that counts in `unanswered` until it returns, and then run `rest` in
    /// the same run, uncounted, with what `command` returned: for a read that
    /// a question follows. A cancelled run runs no `rest`, and logs `label`,
    /// which names the read. Returns the run's task.
    @discardableResult
    public func replace<Value: Sendable>(
        _ label: String,
        counting unanswered: UnansweredCount?,
        _ command: @escaping @MainActor () async -> Value,
        then rest: @escaping @MainActor (Value) async -> Void
    ) -> Task<Void, Never> {
        replace(task: {
            UnansweredCommand.task(counting: unanswered, command) { ended in
                guard !Task.isCancelled else {
                    logger.debug("\(label) cancelled; nothing follows it")
                    return
                }
                switch ended {
                case .success(let value):
                    await rest(value)
                case .failure(let error):
                    preconditionFailure(
                        "A command that throws nothing failed: \(error)"
                    )
                }
            }
        })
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
