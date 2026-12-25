import BaeKitViews

extension WorkBudgets {
    /// The second draw of the results card's list, at the height it measured.
    static let searchListMeasured:
        [(reason: String, views: [String: [ViewWork: Int]])] = [
            (
                "the result list draws again at the height it measured",
                [
                    "ContentSizedScrollView": [.body: 2]
                ]
            )
        ]
    static let typeSearchExceptions = exceptions(
        of: .typeSearch,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 2]
                ]
            )
        ] + searchListMeasured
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
        searchListMeasured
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
