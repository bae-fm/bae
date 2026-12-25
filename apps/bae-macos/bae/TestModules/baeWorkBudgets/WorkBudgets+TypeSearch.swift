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
                    "MacTitleBar": [.body: 5]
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
                    "ContentSizedScrollView": [.body: 3],
                    "MacLibraryRowButton": [.body: 3],
                    "MacSearchCard": [.body: 3],
                    "SearchTrackRow": [.body: 3],
                ]
            ),
        ]
    )
    static let replaceSearchWithSpaceExceptions = exceptions(
        of: .replaceSearchWithSpace,
        [
            (
                "the search field and title bar draw for the space and the emptied search",
                [
                    "MacTitleBar": [.body: 3]
                ]
            )
        ]
    )
}
