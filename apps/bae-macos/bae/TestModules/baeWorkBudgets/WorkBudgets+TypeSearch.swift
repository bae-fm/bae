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
    /// What typing draws again as the results show.
    private static let typedResults =
        [
            (
                "the search field and title bar draw for the text and the result",
                [
                    "MacTitleBar": [ViewWork.body: 2]
                ]
            )
        ] + searchListMeasured
    static let typeSearchExceptions = exceptions(
        of: .search(.typeSearch),
        typedResults
    )
    static let typeSearchOverPickedTrackExceptions = exceptions(
        of: .search(.typeSearchOverPickedTrack),
        typedResults + [
            (
                "the card's row of the found track shows as picked until its list, which clears the picks as it appears, draws it unpicked, and the playlist's row of that track draws unpicked",
                [
                    "MacTrackRow": [.body: 3],
                    "SearchTrackRow": [.body: 2],
                ]
            )
        ]
    )
    static let typeFailingSearchExceptions = exceptions(
        of: .search(.typeFailingSearch),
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
        of: .search(.answerSearchAfterPick),
        searchListMeasured
    )
    static let replaceSearchWithSpaceExceptions = exceptions(
        of: .search(.replaceSearchWithSpace),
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
