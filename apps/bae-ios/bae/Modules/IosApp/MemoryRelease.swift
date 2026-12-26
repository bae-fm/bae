import BaeKit
import BaeKitConcurrency
import BaeKitServices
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
    /// The count each release is a command in, until it ends.
    private let unanswered: UnansweredCount?
    private let warningRelease = CancellableTaskSlot()
    private let backgroundRelease = CancellableTaskSlot()

    init(
        release: @escaping @MainActor () async throws -> Void,
        bugReports: BugReports,
        notifications: NotificationCenter,
        backgroundTasks: BackgroundTasks,
        counting unanswered: UnansweredCount?
    ) {
        self.release = release
        self.bugReports = bugReports
        self.notifications = notifications
        self.backgroundTasks = backgroundTasks
        self.unanswered = unanswered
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
        warningRelease.replace(counting: unanswered) { await self.releaseNow() }
    }

    @objc
    private func enteredBackground() {
        let command = UnansweredCommand.pressed(counting: unanswered)
        backgroundRelease.replace(task: {
            backgroundTasks.run("Release memory") {
                await command.run { await self.releaseNow() }
            }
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
                detail: AppBug("releasing memory failed", error: error),
                to: bugReports
            )
        }
    }
}
