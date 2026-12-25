import BaeKitViews

extension WorkBudgets {
    static let typeSearchAfterWheelExceptions = exceptions(
        of: .typeSearchAfterWheel,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 3]
                ]
            )
        ] + searchListMeasured
    )
    static let deleteTypedSearchAfterWheelExceptions = exceptions(
        of: .deleteTypedSearchAfterWheel,
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [.body: 2]
                ]
            )
        ] + searchListMeasured
    )
    static let focusSearchWithResultsExceptions = exceptions(
        of: .focusSearchWithResults,
        searchListMeasured
    )
    static let showSearchByClickExceptions = exceptions(
        of: .showSearchByClick,
        searchListMeasured
    )
}
