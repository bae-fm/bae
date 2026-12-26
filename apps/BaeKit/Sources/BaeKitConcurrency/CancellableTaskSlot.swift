import BaeKit
import Foundation
import OSLog

private let logger = Logger.bae("CancellableTaskSlot")

/// A single-occupancy slot for a supersedable main-actor task: starting a
/// new run cancels the one still in flight, so at most one is live and a
/// stale result never lands after a newer request.
@MainActor
public final class CancellableTaskSlot {
    /// The run started last, for a caller that waits for it to end; nil
    /// before the first.
    public private(set) var latest: Task<Void, Never>?

    public nonisolated init() {}

    /// Makes the task that runs a slot's operation on the main actor, such as
    /// one that counts the operation as a command of a press.
    public typealias TaskStart = (
        @escaping @MainActor () async -> Void
    ) -> Task<Void, Never>

    /// A plain main-actor task.
    private static let plainTask: TaskStart = { operation in
        Task { @MainActor in await operation() }
    }

    /// Cancel the run in flight and start `operation` in its place.
    public func replace(_ operation: @escaping @MainActor () async -> Void) {
        replace(starting: Self.plainTask, operation)
    }

    /// Cancel the run in flight and start `operation` once `pause` has passed
    /// on `clock`, such as a search's once typing pauses. A run that ends in
    /// its pause, replaced or cancelled, starts no operation.
    public func replace(
        after pause: Duration,
        on clock: any Clock<Duration>,
        _ operation: @escaping @MainActor () async -> Void
    ) {
        replace {
            do {
                try await clock.sleep(for: pause)
                // A pause that ended before the cancel throws nothing.
                try Task.checkCancellation()
            }
            catch {
                return
            }
            await operation()
        }
    }

    /// Cancel the run in flight and start `operation` in its place, in the
    /// task that `start` makes, which it returns.
    @discardableResult
    public func replace(
        starting start: TaskStart,
        _ operation: @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        replace(task: { start(operation) })
    }

    /// Cancel the run in flight and keep the task that `start` returns as the
    /// run in its place.
    @discardableResult
    public func replace(task start: () -> Task<Void, Never>) -> Task<
        Void, Never
    > {
        latest?.cancel()
        let run = start()
        latest = run
        return run
    }

    /// Cancel the run in flight, ship `work` to a detached worker via
    /// `DetachedWork.run`, and deliver on the main actor: the value to
    /// `onSuccess`, any error to `onError`. Cancellation (a newer `replace`,
    /// or `cancel`) is swallowed with a debug log — the superseding run owns
    /// whatever surface the callbacks would have touched.
    public func replace<T: Sendable>(
        _ label: String,
        work: @escaping @Sendable () throws -> T,
        onSuccess: @escaping @MainActor (T) -> Void,
        onError: @escaping @MainActor (Error) -> Void
    ) {
        replace {
            do {
                let value = try await DetachedWork.run(work)
                onSuccess(value)
            }
            catch is CancellationError {
                logger.debug("\(label) cancelled")
            }
            catch {
                onError(error)
            }
        }
    }

    /// Cancel the run in flight, await `work` in a plain main-actor task, and
    /// deliver its result on the main actor, as the `starting:` form does.
    public func replace<T: Sendable>(
        _ label: String,
        work: @escaping @MainActor @Sendable () async throws -> T,
        onSuccess: @escaping @MainActor (T) -> Void,
        onError: @escaping @MainActor (Error) -> Void,
        onFinish: @escaping @MainActor () -> Void = {}
    ) {
        replace(
            label,
            starting: Self.plainTask,
            work: work,
            onSuccess: onSuccess,
            onError: onError,
            onFinish: onFinish
        )
    }

    /// Cancel the run in flight, await `work`, and deliver its result on the
    /// main actor. The operation itself owns the runtime on which it executes;
    /// this slot owns only replacement and UI delivery. `onFinish` runs last,
    /// after the success, error or cancellation path has finished. `start`
    /// makes the run's task.
    public func replace<T: Sendable>(
        _ label: String,
        starting start: TaskStart,
        work: @escaping @MainActor @Sendable () async throws -> T,
        onSuccess: @escaping @MainActor (T) -> Void,
        onError: @escaping @MainActor (Error) -> Void,
        onFinish: @escaping @MainActor () -> Void = {}
    ) {
        let operation: @MainActor () async -> Void = {
            defer { onFinish() }
            do {
                let value = try await work()
                try Task.checkCancellation()
                onSuccess(value)
            }
            catch is CancellationError {
                logger.debug("\(label) cancelled")
            }
            catch {
                onError(error)
            }
        }
        replace(starting: start, operation)
    }

    /// Cancel the run in flight without starting a new one.
    public func cancel() {
        latest?.cancel()
    }
}
