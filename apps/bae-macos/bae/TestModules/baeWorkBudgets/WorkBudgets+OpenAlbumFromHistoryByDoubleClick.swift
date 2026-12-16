import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromHistoryByDoubleClickTurns = TurnException(
        interaction: .openAlbumFromHistoryByDoubleClick,
        turns: 7,
        reason:
            "the library lays out after selection and again when the page is ready, and the decoded cover updates its layout"
    )

    static let openAlbumFromHistoryByDoubleClickExceptions = exceptions(
        of: .openAlbumFromHistoryByDoubleClick,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the grid runs its body again at each step as the page's answers arrive one at a time",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
        ]
    )
}
