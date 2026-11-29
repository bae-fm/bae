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
    public private(set) var steps: StorageSetupFollowing?
    public private(set) var error: DisplayError?
    private var task: Task<Void, Never>?

    public init() {}

    public var isRunning: Bool { task != nil }

    /// Run `operation`, once `notification` has been posted when one is
    /// given. The task it returns ends once the reconnect's outcome shows.
    @discardableResult
    public func run(
        sync: Sync,
        after notification: Notification.Name? = nil,
        _ operation:
            @escaping (BridgeLibrarySetup) async throws -> BridgeStorageSetup
    ) -> Task<Void, Never> {
        error = nil
        let running = sync.followStorageSetup()
        steps = running
        let task = Task {
            defer {
                self.task = nil
                steps = nil
            }
            do {
                if let notification {
                    for await _ in NotificationCenter.default.notifications(
                        named: notification
                    ) {
                        break
                    }
                }
                _ = try await operation(running.setup)
            }
            catch is CancellationError {
                logger.debug("Signing in to storage again cancelled")
            }
            catch {
                logger.error(
                    "Signing in to storage again failed: \(String(reflecting: error))"
                )
                self.error = DisplayError(error)
            }
        }
        self.task = task
        return task
    }

    public func cancel() {
        task?.cancel()
    }
}
