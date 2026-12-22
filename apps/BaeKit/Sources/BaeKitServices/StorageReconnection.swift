import BaeKit
import BaeKitStore
import Foundation
import Observation
import os.log

private let logger = Logger.bae("StorageReconnection")

/// A reconnect of the library's recorded storage: its steps while it runs and
/// its failure after. The Sync page comes back on its own once the location
/// is connected.
@MainActor
@Observable
public final class StorageReconnection {
    /// Where the reconnect stands.
    public enum State {
        /// No reconnect runs, and the last one ended with nothing to say: it
        /// signed in, or the person cancelled it.
        case idle
        /// A reconnect runs, and `steps` follows its setup.
        case running(Task<Void, Never>, steps: StorageSetupFollowing)
        /// The last reconnect failed, for this reason.
        case failed(DisplayError)
    }

    public private(set) var state = State.idle

    public init() {}

    public var isRunning: Bool {
        if case .running = state { return true }
        return false
    }

    /// The steps of the reconnect that runs.
    public var steps: StorageSetupFollowing? {
        if case .running(_, let steps) = state { return steps }
        return nil
    }

    /// Why the last reconnect failed.
    public var error: DisplayError? {
        if case .failed(let error) = state { return error }
        return nil
    }

    /// Run `operation`, once `notification` has been posted when one is
    /// given, and count it in `commandCount` from that post, or from now
    /// without one. A reconnect that already runs is left to finish.
    public func run(
        sync: Sync,
        counting commandCount: UnansweredCount?,
        after notification: Notification.Name? = nil,
        _ operation:
            @escaping (BridgeStorageSetupRun) async throws -> BridgeStorageSetup
    ) {
        guard !isRunning else {
            logger.debug("A reconnect already runs")
            return
        }
        let following = sync.followStorageSetup()
        // The task starts on the main actor once this call returns, so its
        // end always follows the running state.
        let task =
            if let notification {
                Self.task(after: notification, counting: commandCount) {
                    [self] in
                    await reconnect(following.setup, operation)
                }
            }
            else {
                UnansweredCommand.task(counting: commandCount) { [self] in
                    await reconnect(following.setup, operation)
                }
            }
        state = .running(task, steps: following)
    }

    /// A task that runs `command` once `notification` is posted, counted from
    /// the post. It listens from this call on, so it misses no post made after
    /// it. A cancel ends the wait and runs `command` in the cancelled task.
    private static func task(
        after notification: Notification.Name,
        counting commandCount: UnansweredCount?,
        _ command: @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        let (posts, post) = AsyncStream.makeStream(
            of: UnansweredCommand.self,
            bufferingPolicy: .bufferingOldest(1)
        )
        let observer = NotificationCenter.default.addObserver(
            forName: notification,
            object: nil,
            queue: nil
        ) { _ in
            post.yield(.pressed(counting: commandCount))
        }
        return Task {
            var posted: UnansweredCommand?
            for await first in posts {
                posted = first
                break
            }
            NotificationCenter.default.removeObserver(observer)
            await (posted ?? .pressed(counting: commandCount)).run(command)
        }
    }

    /// Run `operation` on `setup` and show how it ended.
    private func reconnect(
        _ setup: BridgeStorageSetupRun,
        _ operation: (BridgeStorageSetupRun) async throws -> BridgeStorageSetup
    ) async {
        do {
            _ = try await operation(setup)
            state = .idle
        }
        catch is CancellationError {
            logger.debug("Signing in to storage again cancelled")
            state = .idle
        }
        catch {
            logger.error(
                "Signing in to storage again failed: \(String(reflecting: error))"
            )
            state = DisplayError(error).map { .failed($0) } ?? .idle
        }
    }

    public func cancel() {
        if case .running(let task, _) = state { task.cancel() }
    }
}
