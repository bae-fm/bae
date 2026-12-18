import BaeKitViews

extension WorkBudgets {
    static let typeSearchTurns = TurnException(
        interaction: .typeSearch,
        turns: 4,
        reason:
            "the window lays out for the typed text and the result card's size"
    )
    static let typeSearchExceptions = exceptions(
        of: .typeSearch,
        [
            (
                "the search field and title bar draw for the text, the result and the open card",
                [
                    "MacSearchField": [.body: 2],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the window redraws when the results card reports its measured height",
                [
                    "MacMainWindow": [.body: 3],
                    "MacMainWindowContainer": [.body: 3],
                    "PlaybackFailureAlert": [.body: 3],
                ]
            ),
            (
                "the card draws its rows and headings while it measures and shows the results",
                [
                    "Artwork": [.body: 2],
                    "ContentSizedScrollView": [.body: 3],
                    "MacEyebrow": [.body: 2],
                    "MacLibraryRow": [.body: 1],
                    "MacLibraryRowButton": [.body: 3],
                    "MacSearchCard": [.body: 3],
                    "MacSearchSection": [.body: 2],
                    "MacTrackRow": [.body: 1],
                    "SearchTrackRow": [.body: 3],
                    "ShadowedFace": [.body: 2],
                    "StableOptionalText": [.body: 1],
                    "Stars": [.body: 1],
                ]
            ),
        ]
    )
}
