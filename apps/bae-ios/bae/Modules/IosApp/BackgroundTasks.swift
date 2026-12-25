import BaeKit
import UIKit
import os.log

private let logger = Logger.bae("BackgroundTasks")

/// Runs work in a background task of iOS, which keeps iOS from suspending bae
/// while the work runs. `begin` and `end` are UIKit's two calls, which a test
/// replaces to count them.
@MainActor
public struct BackgroundTasks {
    let begin: (String, @escaping @MainActor @Sendable () -> Void) -> UIBackgroundTaskIdentifier
    let end: (UIBackgroundTaskIdentifier) -> Void

    public static let application = BackgroundTasks(
        begin: { name, expired in
            UIApplication.shared.beginBackgroundTask(withName: name, expirationHandler: expired)
        },
        end: { UIApplication.shared.endBackgroundTask($0) }
    )

    /// Run `work` in a background task named `name`, which ends once: when
    /// `work` ends, or first when iOS expires the task, which also cancels
    /// `work`. Returns the task that runs `work`.
    @discardableResult
    func run(
        _ name: String,
        _ work: @escaping @MainActor () async -> Void
    ) -> Task<Void, Never> {
        let running = RunningBackgroundTask(end: end)
        running.identifier = begin(name) { running.expire() }
        if running.identifier == .invalid {
            logger.warning("iOS gave no background task for \(name), which runs without one")
        }
        let task = Task {
            await work()
            running.finish()
        }
        running.work = task
        return task
    }
}

/// One background task between its begin and its end.
@MainActor
private final class RunningBackgroundTask {
    private let end: (UIBackgroundTaskIdentifier) -> Void
    /// The task iOS gave; `.invalid` once ended, or when iOS gave none.
    var identifier = UIBackgroundTaskIdentifier.invalid
    var work: Task<Void, Never>?

    init(end: @escaping (UIBackgroundTaskIdentifier) -> Void) {
        self.end = end
    }

    func expire() {
        work?.cancel()
        finish()
    }

    func finish() {
        guard identifier != .invalid else { return }
        end(identifier)
        identifier = .invalid
    }
}
