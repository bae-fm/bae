import BaeKitViews

/// The exceptions to the default budgets as a typed catalog search lists what
/// the catalog answers with.
extension WorkBudgets {
    static let searchCatalogTurns = TurnException(
        interaction: .searchCatalog,
        turns: 7,
        reason:
            "SwiftUI lays the Find online pane out as the running search shows, as its release lists and as that release's cover fails to load"
    )
    static let searchCatalogExceptions = exceptions(
        of: .searchCatalog,
        [
            (
                "the pane's read answers several times as the search starts and finishes, and each time the Find online pane's views run their bodies again, in some runs down to the search form's fields and buttons",
                [
                    "AutocompleteTextField": [.body: 10],
                    "CandidateRuntimeReader": [.body: 5],
                    "FieldColumn": [.body: 5],
                    "FindOnlineDiscogsBar": [.body: 5],
                    "FindOnlineHeader": [.body: 5],
                    "FindOnlineSectionGlyphView": [.body: 10],
                    "FindOnlineSectionHeader": [.body: 10],
                    "ImportSearchFormView": [.body: 5],
                    "MacButton": [.body: 11],
                    "MacEyebrow": [.body: 10],
                    "MacFindOnline": [.body: 5],
                    "MacFindOnlineContainer": [.body: 5],
                    "MacHairline": [.body: 3],
                    "MacItem": [.body: 5],
                    "MacNotice": [.body: 5],
                    "MacProgress": [.body: 2],
                    "MacSegmentedControl": [.body: 5],
                    "MacTextField": [.body: 10],
                    "SecondaryButtonStyle.Face": [.body: 6],
                    "StatusGlyph": [.body: 5],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
            (
                "the results draw the running search and then the release it found, down to each cell of its row",
                [
                    "FindOnlineSearchResults": [.body: 4],
                    "MacPressingTable": [.body: 5],
                    "MacReleaseCard": [.body: 3],
                    "MacReleaseGroup": [.body: 2],
                    "MacSourcedValue": [.body: 15],
                    "PressingCell": [.body: 10],
                    "PressingTableRow": [.body: 2],
                    "ReleaseGroupListContent": [.body: 4],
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
