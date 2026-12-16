import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction {
    /// A tap on an album's tile in the grid opens the album's detail.
    case openAlbumDetail
    /// Choosing History in the person's menu opens History, which lists the
    /// library's plays under their days.
    case openHistory
    /// Choosing History in the person's menu opens History of a library with
    /// no plays, which says so.
    case openEmptyHistory
    /// Choosing a person in History's menu of whose plays lists that person's
    /// plays alone.
    case showAPersonsPlays
    /// Choosing a person with no plays in History's menu says there are no
    /// plays from them.
    case showAPersonWithNoPlays
    /// A tap on a play in History opens the play's album.
    case openPlayedAlbum
    /// Choosing Libraries in the library screen's More menu opens the screen
    /// that lists the device's libraries.
    case openLibraries
    /// Back on Libraries returns to the library screen.
    case leaveLibraries
    /// Choosing Details… in a library's row menu opens a sheet with how the
    /// library stands and where it is stored.
    case openLibraryDetails
    /// A tap on another library's row opens it in place of the open one.
    case switchLibrary
    /// Choosing Remove… in another library's row menu asks whether to remove
    /// it.
    case askToRemoveLibrary
    /// Choosing Remove in the question removes the library and lists the
    /// rest.
    case removeLibrary
    /// Choosing Remove… in the open library's row menu closes the library.
    case removeOpenLibrary
    case openTransferActivity
    case closeTransferActivity
    case openPinningFromActivity
    case pausePinningFromActivity
    case resumePinningFromActivity
    case openSyncFromActivity
    case showActivityProblem
    case dismissActivityProblem
    case pausePinQueue
    case resumePinQueue
    case retryPinQueue
    case retryPin
    case showPinFailure
    case cancelPin
    case choosePinsAtOnce
    case leavePinning
    case openStorageReleases
    case filterStoragePinned
    case filterStorageNotPinned
    case filterStorageAll
    case leaveStorageReleases
    case pinAlbumRelease
    case askToUnpinAlbumRelease
    case unpinAlbumRelease
}

/// The iOS app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] =
        [
            openAlbumDetailTurns, openHistoryTurns, openEmptyHistoryTurns, showAPersonsPlaysTurns,
            showAPersonWithNoPlaysTurns, openPlayedAlbumTurns, openLibrariesTurns,
            leaveLibrariesTurns,
            removeOpenLibraryTurns, openLibraryDetailsTurns, askToRemoveLibraryTurns,
            removeLibraryTurns, switchLibraryTurns,
        ] + transferTurns

    static let exceptions: [Exception] =
        openAlbumDetailExceptions + openHistoryExceptions + openEmptyHistoryExceptions
        + showAPersonsPlaysExceptions + showAPersonWithNoPlaysExceptions
        + openPlayedAlbumExceptions + openLibrariesExceptions + leaveLibrariesExceptions
        + openLibraryDetailsExceptions + switchLibraryExceptions
        + askToRemoveLibraryExceptions + removeLibraryExceptions
        + removeOpenLibraryExceptions + transferExceptions
}
