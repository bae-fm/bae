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
                    "MacSearchField": [.body: 3],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the window redraws when the results card reports its measured height",
                [
                    "CastRefusalAlert": [.body: 3],
                    "MacMainWindow": [.body: 3],
                    "MacMainWindowContainer": [.body: 3],
                    "PlaybackFailureAlert": [.body: 3],
                ]
            ),
            (
                "the card draws its rows and headings while it measures and shows the results",
                [
                    "Artwork": [.body: 6],
                    "ContentSizedScrollView": [.body: 3],
                    "MacEyebrow": [.body: 6],
                    "MacLibraryRow": [.body: 3],
                    "MacLibraryRowButton": [.body: 3],
                    "MacSearchCard": [.body: 3],
                    "MacSearchSection": [.body: 6],
                    "MacTrackRow": [.body: 3],
                    "SearchTrackRow": [.body: 3],
                    "ShadowedFace": [.body: 4],
                    "StableOptionalText": [.body: 3],
                    "Stars": [.body: 3],
                ]
            ),
        ]
    )
}
