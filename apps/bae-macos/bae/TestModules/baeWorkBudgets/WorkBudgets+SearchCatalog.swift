import BaeKitViews

/// The exceptions to the default budgets as a typed catalog search lists what
/// the catalog answers with.
extension WorkBudgets {
    static let searchCatalogTurns = TurnException(
        interaction: .searchCatalog,
        turns: 8,
        reason:
            "SwiftUI lays the Find online pane out as the running search shows, as its release lists and as that release's cover fails to load; a ceiling: the highest of the runs, whose counts differ"
    )
    static let searchCatalogExceptions = exceptions(
        of: .searchCatalog,
        [
            (
                "the pane's read answers several times as the search starts and finishes, and each time the Find online pane's views run their bodies again, in some runs down to the search form's fields and buttons",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "CandidateRuntimeReader": [.body: 6],
                    // a ceiling: the highest of the runs, whose counts differ
                    "FindOnlineDiscogsBar": [.body: 6],
                    "FindOnlineSectionGlyphView": [.body: 10],
                    // a ceiling: the highest of the runs, whose counts differ
                    "FindOnlineSectionHeader": [.body: 12],
                    "MacEyebrow": [.body: 10],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacFindOnline": [.body: 6],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacFindOnlineContainer": [.body: 6],
                    "MacHairline": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacItem": [.body: 6],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacNotice": [.body: 6],
                    "MacProgress": [.body: 2],
                    "StatusGlyph": [.body: 5],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
            (
                "the results draw the running search and then the release it found, down to each cell of its row",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "FindOnlineSearchResults": [.body: 5],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacPressingTable": [.body: 6],
                    "MacReleaseCard": [.body: 3],
                    "MacSourcedValue": [.body: 15],
                    "PressingCell": [.body: 10],
                    "PressingTableRow": [.body: 2],
                    // a ceiling: the highest of the runs, whose counts differ
                    "ReleaseGroupListContent": [.body: 5],
                    // a ceiling: the highest of the runs, whose counts differ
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
