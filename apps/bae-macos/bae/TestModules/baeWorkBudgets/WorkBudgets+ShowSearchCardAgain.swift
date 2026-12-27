import BaeKitViews

extension WorkBudgets {
    static let typeSearchAfterWheelExceptions = exceptions(
        of: .search(.typeSearchAfterWheel),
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
        of: .search(.deleteTypedSearchAfterWheel),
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
        of: .search(.focusSearchWithResults),
        searchListMeasured
    )
    static let showSearchByClickExceptions = exceptions(
        of: .search(.showSearchByClick),
        searchListMeasured
    )
}
