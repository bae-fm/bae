import BaeKitViews

/// The exceptions to the default budgets as a typed catalog search lists what
/// the catalog answers with.
extension WorkBudgets {
    static let searchCatalogTurns = TurnException(
        interaction: .searchCatalog,
        turns: 6,
        reason:
            "SwiftUI lays the Find online pane out in each frame in which the search's head, sources or cards change; fresh launches count from 4 to 6 turns, as the reads fall in fewer or more frames"
    )
    static let searchCatalogExceptions = exceptions(
        of: .searchCatalog,
        [
            (
                "the pane draws the search form's commit, then each change of the search's head, sources and cards, which three reads deliver one at a time",
                [
                    "CandidateRuntimeReader": [.body: 5],
                    "MacFindOnline": [.body: 5],
                    "MacFindOnlineContainer": [.body: 5],
                ]
            ),
            (
                "the results draw the running search and then the release it found, down to each cell of its row",
                [
                    // Fresh launches count from 3 to 4.
                    "FindOnlineSearchResults": [.body: 4],
                    // Fresh launches count from 4 to 5.
                    "MacPressingTable": [.body: 5],
                    "MacReleaseCard": [.body: 2],
                    "PressingCell": [.body: 10],
                    "PressingTableRow": [.body: 2],
                    // Fresh launches count from 3 to 4.
                    "ReleaseGroupListContent": [.body: 4],
                    // Fresh launches count from 3 to 4.
                    "ReleaseGroupListView": [.body: 4],
                ]
            ),
            (
                "the release's cover draws again as its load starts and as the catalog answers that it has no picture",
                [
                    "Artwork": [.body: 3]
                ]
            ),
        ]
    )
}
