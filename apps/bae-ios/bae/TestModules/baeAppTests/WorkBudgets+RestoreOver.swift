import BaeKitViews

/// The interactions with the screen that restores over this iPhone's copy.
enum RestoreOverInteraction {
    /// Typing into the restore-over screen's field turns Restore on.
    case typeCode
    /// A tap on Restore restores over this iPhone's copy, and the running
    /// restore takes the screen.
    case restore
    /// A tap on Restore with a code that doesn't read says so.
    case restoreUnreadableCode
    /// A tap on Restore with an S3 code that has no key asks for the key.
    case askForKey
    /// A tap on Add on that S3 key sheet starts the restore with the key.
    case addKey
    /// A tap on Cancel on that S3 key sheet goes back to the code.
    case cancelKey
    /// A tap on Cancel stops the running restore.
    case cancelRestore
    /// A new state from core redraws the running restore.
    case followRestore
    /// A tap on Back leaves the restore-over screen.
    case back
    /// A swipe from the leading edge leaves the restore-over screen.
    case backBySwipe
    /// A finish of a restore that fails says why.
    case failFinish
}

/// The exceptions to the default budgets for the screen that restores over
/// this iPhone's copy.
extension WorkBudgets {
    static let restoreOverCopyExceptions: [Exception] = exceptions(
        of: .restoreOver(.restore),
        [
            (
                "the running restore takes the screen as it starts, draws its step as it follows core's states, and again as the first state brings Cancel",
                runningRestoreBodies
            )
        ]
    )

    static let addRestoreOverKeyExceptions: [Exception] = exceptions(
        of: .restoreOver(.addKey),
        [
            (
                "the running restore takes the sheet's place as it starts, draws its step as it follows core's states, and again as the first state brings Cancel",
                runningRestoreBodies
            )
        ]
    )

    static let followRestoreOverExceptions: [Exception] = exceptions(
        of: .restoreOver(.followRestore),
        [
            (
                "a state from core reaches the running restore without running the screen around it",
                ["RestoreOverScreen": [.body: 0]]
            )
        ]
    )

    /// The bodies of a restore's running step, from its start until Cancel
    /// shows.
    private static var runningRestoreBodies: [String: [ViewWork: Int]] {
        [
            "IosScreen": [.body: 3],
            "BootstrapStatusLine": [.body: 2],
            "IosWelcomeAddCodeRunning": [.body: 3],
            "IosWelcomeAddCodeAdding": [.body: 3],
            "InProgressScreen": [.body: 3],
            "IosProgressContainer": [.body: 4],
            "RunningLines": [.body: 2],
        ]
    }
}
