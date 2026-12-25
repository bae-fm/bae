import BaeKitViews

extension WorkBudgets {
    /// The draws of a hidden results card as it shows again with new rows.
    private static let searchCardShownAgain:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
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
                ]
            ),
        ]
    static let typeSearchAfterWheelExceptions = exceptions(
        of: .typeSearchAfterWheel,
        [
            (
                "the search field and title bar draw for the text, the result and the open card",
                [
                    "MacTitleBar": [.body: 4]
                ]
            )
        ] + searchCardShownAgain
    )
    static let deleteTypedSearchAfterWheelExceptions = exceptions(
        of: .deleteTypedSearchAfterWheel,
        [
            (
                "the search field and title bar draw for the text, the result and the open card",
                [
                    "MacTitleBar": [.body: 4]
                ]
            ),
            (
                "the card draws the track's row while it measures and shows the results",
                [
                    "SearchTrackRow": [.body: 3]
                ]
            ),
        ] + searchCardShownAgain
    )
    static let focusSearchWithResultsExceptions = exceptions(
        of: .focusSearchWithResults,
        searchCardShownAgain
    )
}
