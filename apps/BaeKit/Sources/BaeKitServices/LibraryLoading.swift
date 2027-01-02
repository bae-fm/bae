import BaeKit
import BaeKitStore
import os

private let logger = Logger.bae("LibraryLoading")

/// One start of the app, or one open of a library, as the app follows it:
/// which work core says runs, and the steps of that work. Make one for each
/// call, hand the call its `loading` and `cancellation`, and stop it once the
/// call answers.
@MainActor
public final class LibraryLoading {
    /// What the call is handed, which core writes its work into.
    public nonisolated let loading: BridgeLibraryLoading
    /// What the call is handed, which `cancel` sends.
    public nonisolated let cancellation: BridgeCancellation
    /// The steps of the open.
    public let openProgress: LibraryOpenProgress
    /// Where finishing a reset or a restore stands, and the counted step it
    /// runs.
    public let finishing: BootstrapFollowing
    /// The steps of finishing a reset, whose screen can cancel its sign-in.
    public let resetSteps: DeviceResetSteps
    private let bugReporter: BugReports
    private var work: ScreenSubscription<StartWorkSubscription>?

    /// `loading` and `cancellation` are the bridge's, or a test's.
    public init(
        loading: BridgeLibraryLoading,
        cancellation: BridgeCancellation,
        bugReporter: BugReports
    ) {
        self.loading = loading
        self.cancellation = cancellation
        self.bugReporter = bugReporter
        openProgress = LibraryOpenProgress(
            opening: loading.opening(),
            bugReporter: bugReporter
        )
        finishing = BootstrapFollowing(
            setup: loading.setup(),
            bugReporter: bugReporter
        )
        resetSteps = DeviceResetSteps(
            following: finishing,
            cancellation: cancellation
        )
    }

    /// Call `onWork` with `first`, the work the call begins with, then with
    /// each other work core says runs, until `stop`.
    func follow(
        from first: BridgeStartWork,
        onWork: @escaping @MainActor (BridgeStartWork) -> Void
    ) {
        let bugReporter = bugReporter
        var running = first
        onWork(first)
        work = ScreenSubscription(
            changesOf: loading.subscribeWork(),
            // The work runs before a library opens, so no test counts it.
            unanswered: nil,
            onValue: { work in
                guard work != running else { return }
                running = work
                onWork(work)
            },
            onError: { error in
                // The work ends only when `loading` does; any other failure
                // is the bridge breaking its own guarantee.
                logger.reportBug(
                    operation: "StartWorkSubscription.next",
                    detail: AppBug(
                        "a library's loading answered an error",
                        error: error
                    ),
                    to: bugReporter
                )
            }
        )
    }

    /// Ask core to stop finishing a restore, or the sign-in before finishing
    /// a reset.
    public func cancel() {
        cancellation.cancel()
    }

    /// Stop following: `onWork` hears no more work, and the steps stay as they
    /// last were.
    func stop() {
        work?.stop()
        work = nil
        finishing.stop()
    }
}
