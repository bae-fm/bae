import BaeKitViews

/// The exceptions to the default budgets as a typed catalog search lists what
/// the catalog answers with.
extension WorkBudgets {
    static let searchCatalogTurns = TurnException(
        interaction: .searchCatalog,
        turns: 8,
        reason:
            "SwiftUI lays the Find online pane out as the running search shows, as its release lists and as that release's cover fails to load; repeats count from 3 to 9 turns"
    )
    static let searchCatalogExceptions = exceptions(
        of: .searchCatalog,
        [
            (
                "the pane's read answers several times as the search starts and finishes, and each time the Find online pane's views run their bodies again, in some runs down to the search form's fields and buttons",
                [
                    // Repeats count from 3 to 7.
                    "CandidateRuntimeReader": [.body: 6],
                    // Repeats count from 3 to 7.
                    "FindOnlineDiscogsBar": [.body: 6],
                    // Repeats count from 6 to 14.
                    "FindOnlineSectionHeader": [.body: 12],
                    // Repeats count from 3 to 7.
                    "MacFindOnline": [.body: 6],
                    // Repeats count from 3 to 7.
                    "MacFindOnlineContainer": [.body: 6],
                    "MacHairline": [.body: 3],
                    // Repeats count from 3 to 7.
                    "MacItem": [.body: 6],
                    // Repeats count from 3 to 7.
                    "MacNotice": [.body: 6],
                    "MacProgress": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
            (
                "the results draw the running search and then the release it found, down to each cell of its row",
                [
                    // Repeats count from 2 to 6.
                    "FindOnlineSearchResults": [.body: 5],
                    // Repeats count from 2 to 8.
                    "MacPressingTable": [.body: 6],
                    "MacReleaseCard": [.body: 3],
                    "MacSourcedValue": [.body: 15],
                    "PressingCell": [.body: 10],
                    "PressingTableRow": [.body: 2],
                    // Repeats count from 2 to 6.
                    "ReleaseGroupListContent": [.body: 5],
                    // Repeats count from 2 to 6.
                    "ReleaseGroupListView": [.body: 5],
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
