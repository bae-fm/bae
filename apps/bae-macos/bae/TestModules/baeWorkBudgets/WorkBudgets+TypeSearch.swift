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
                "the card's container reads the live search, so it draws as the card shows, takes the result and reports its measured height",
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
                    "MacTitleBar": [.body: 2]
                ]
            )
        ]
    )
}
