import BaeKit
import BaeKitConcurrency
import BaeKitStore
import UIKit
import os.log

private let logger = Logger.bae("MemoryRelease")

/// Gives back the memory the open library's store keeps cached each time iOS
/// warns of low memory and each time bae goes to the background. It lives with
/// one open library: made once the library is wired up, and stopped before the
/// library closes, which also cancels a release still running, so none reaches
/// a closed library.
@MainActor
final class MemoryRelease: NSObject {
    private let release: @MainActor () async throws -> Void
    private let bugReports: BugReports
    private let notifications: NotificationCenter
    private let backgroundTasks: BackgroundTasks
    private let warningRelease = CancellableTaskSlot()
    private let backgroundRelease = CancellableTaskSlot()

    init(
        release: @escaping @MainActor () async throws -> Void,
        bugReports: BugReports,
        notifications: NotificationCenter,
        backgroundTasks: BackgroundTasks
    ) {
        self.release = release
        self.bugReports = bugReports
        self.notifications = notifications
        self.backgroundTasks = backgroundTasks
        super.init()
        notifications.addObserver(
            self,
            selector: #selector(warnedOfLowMemory),
            name: UIApplication.didReceiveMemoryWarningNotification,
            object: nil
        )
        notifications.addObserver(
            self,
            selector: #selector(enteredBackground),
            name: UIApplication.didEnterBackgroundNotification,
            object: nil
        )
    }

    /// Stop observing and cancel a release still running.
    func stop() {
        notifications.removeObserver(self)
        warningRelease.cancel()
        backgroundRelease.cancel()
    }

    @objc
    private func warnedOfLowMemory() {
        warningRelease.replace { await self.releaseNow() }
    }

    @objc
    private func enteredBackground() {
        backgroundRelease.replace(task: {
            backgroundTasks.run("Release memory") { await self.releaseNow() }
        })
    }

    private func releaseNow() async {
        do {
            // A release cancelled before it starts must make no call: its
            // library may have closed.
            try Task.checkCancellation()
            try await release()
        }
        catch BridgeError.Cancelled {
            logger.debug("A memory release ended because its library closed")
        }
        catch BridgeError.ShuttingDown {
            logger.debug("A memory release ended because bae is shutting down")
        }
        catch is CancellationError {
            logger.debug("A memory release was cancelled")
        }
        catch {
            logger.reportBug(
                operation: "AppHandle.releaseMemory",
                detail: String(reflecting: error),
                to: bugReports
            )
        }
    }
}
