import BaeKitViews

extension WorkBudgets {
    static let typeSearchTurns = TurnException(
        interaction: .typeSearch,
        turns: 5,
        reason:
            "the window lays out as each search answers and as the card measures its results"
    )
    static let typeSearchExceptions = exceptions(
        of: .typeSearch,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 180]
                ]
            ),
            (
                "each typed character starts a search, and the views draw again as each search answers",
                [
                    "ContentSizedScrollView": [.body: 3],
                    "MacButton": [.body: 4],
                    "MacCheckbox": [.body: 2],
                    "MacLibraryRow": [.body: 20],
                    "MacLibraryRowButton": [.body: 30],
                    "MacMainWindow": [.body: 3],
                    "MacMainWindowContainer": [.body: 3],
                    "MacMenuOpener": [.body: 4],
                    "MacSearchCard": [.body: 3],
                    "MacSearchField": [.body: 2],
                    "MacSectionTabs": [.body: 2],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                    "MacTitleBar": [.body: 5],
                    "MacTrackRow": [.body: 100],
                    "PlaybackFailureAlert": [.body: 3],
                    "SearchTrackRow": [.body: 150],
                ]
            ),
        ]
    )
}
