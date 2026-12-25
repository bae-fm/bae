import BaeKitViews

extension WorkBudgets {
    static let typeSearchExceptions = exceptions(
        of: .typeSearch,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 2]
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
    static let typeFailingSearchExceptions = exceptions(
        of: .typeFailingSearch,
        [
            (
                "the search field and title bar draw for the text and the failure",
                [
                    "MacTitleBar": [.body: 2]
                ]
            )
        ]
    )
    static let answerSearchAfterPickExceptions = exceptions(
        of: .answerSearchAfterPick,
        [
            (
                "the card draws its rows while it measures and shows the new results",
                [
                    "ContentSizedScrollView": [.body: 2],
                    "MacLibraryRowButton": [.body: 2],
                    "MacSearchCard": [.body: 2],
                ]
            )
        ]
    )
    static let replaceSearchWithSpaceExceptions = exceptions(
        of: .replaceSearchWithSpace,
        [
            (
                "the search field and title bar draw for the space and the emptied search",
                [
                    "MacTitleBar": [.body: 2]
                ]
            )
        ]
    )
}
