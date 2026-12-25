import BaeKitViews

extension WorkBudgets {
    /// The draws of a hidden results card as it shows again with new rows.
    private static let searchCardShownAgain:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the card's container reads the live search, so it draws as the card shows and reports its measured height",
                [
                    "MacSearchCardContainer": [.body: 3]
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
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 3]
                ]
            )
        ] + searchCardShownAgain
    )
    static let deleteTypedSearchAfterWheelExceptions = exceptions(
        of: .deleteTypedSearchAfterWheel,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 2]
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
