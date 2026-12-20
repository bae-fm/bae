import BaeKitViews

/// Actions the person can take in a release's Storage sheet on the album page.
enum StorageActionInteraction: Hashable, Sendable {
    /// Pin queues the release's files to download to this Mac.
    case pinRelease
    /// Cancel pinning ends a pin that waits in the download queue.
    case cancelPinning
    /// Unpin asks before it removes the release's files from this Mac.
    case askToUnpinRelease
    /// Move to cloud asks before it moves the release.
    case askToMoveReleaseToCloud
    /// Unpin on the question unpins the release.
    case confirmUnpinRelease
    /// Move to cloud on the question moves the release.
    case confirmMoveReleaseToCloud
    /// Pin on a release whose pin failed queues the pin again.
    case retryFailedPin
    /// Move to This Mac… asks for the folder to move the files into.
    case askWhereToMoveToThisMac
}

extension WorkBudgets {
    static let storageActionTurnExceptions: [TurnException] = [
        TurnException(
            interaction: .storageAction(.confirmUnpinRelease),
            turns: 4,
            reason:
                "the question closes over the Storage sheet, the sheet takes the keys back, and its band and buttons lay out again when the unpinned release's state arrives"
        ),
        TurnException(
            interaction: .storageAction(.confirmMoveReleaseToCloud),
            turns: 4,
            reason:
                "the question closes over the Storage sheet, the sheet takes the keys back, and its band and buttons lay out again when the moved release's state arrives"
        ),
    ]
}
