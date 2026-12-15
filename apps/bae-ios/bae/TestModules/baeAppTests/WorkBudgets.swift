import WorkBudgetTable

/// An interaction the person has with the app, which one interaction test
/// performs.
enum Interaction {
    /// A tap on an album's tile in the grid opens the album's detail.
    case openAlbumDetail
}

/// The iOS app's budgets of SwiftUI work (`WorkBudgetTable`).
enum WorkBudgets: WorkBudgetTable {
    typealias BudgetedInteraction = Interaction

    static let turnExceptions: [TurnException] = [openAlbumDetailTurns]

    static let exceptions: [Exception] = openAlbumDetailExceptions
}
