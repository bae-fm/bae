import BaeKitViews

/// What the person does in a release's Storage sheet on the album page, and
/// what core pushes while it shows.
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
    /// Retry on a pin that waits for an original queues the pin again.
    case retryWaitingPin
    /// Reveal in Finder on the notice of a release's missing original shows
    /// where it was.
    case revealOriginal
    /// Details on a failed pin's notice opens the alert with its causes.
    case showPinFailureDetails
    /// Cancel upload on a failed move to the cloud ends the move.
    case cancelFailedMove
    /// Move to This Mac… asks for the folder to move the files into.
    case askWhereToMoveToThisMac
    /// Export… asks for the folder to copy the files into.
    case askWhereToExport
    /// Save as… asks for the folder and the format.
    case askWhichFormat
    /// A press on a heading asks for the files in that column's order.
    case sortFiles
    /// Core answers the files in the order a press asked for.
    case showSortedFiles
    /// A press on the sorted heading reverses the sort.
    case reverseFileSort
    /// A scroll of the files.
    case scrollFiles
    /// Retry after a failed read of the files.
    case retryFiles
    /// Done or Escape closes the sheet.
    case closeSheet
    /// Core pushes the release's files again, with a new one.
    case readNewFiles
    /// Core pushes the upload's progress.
    case advanceUpload
    /// Core answers that the release left the library.
    case loseRelease
    /// Manage storage… in the album's menu opens the release's Storage sheet.
    case manageStorage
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
