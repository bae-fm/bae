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
}

/// The iOS app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] = [
        openAlbumDetailTurns, openHistoryTurns, openEmptyHistoryTurns, showAPersonsPlaysTurns,
        showAPersonWithNoPlaysTurns, openPlayedAlbumTurns,
    ]

    static let exceptions: [Exception] =
        openAlbumDetailExceptions + openHistoryExceptions + openEmptyHistoryExceptions
        + showAPersonsPlaysExceptions + showAPersonWithNoPlaysExceptions
        + openPlayedAlbumExceptions
}
