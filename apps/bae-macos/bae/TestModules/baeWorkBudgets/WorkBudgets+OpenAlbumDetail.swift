import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 4,
        reason:
            "the library lays out after selection and again when the page is ready. The grid then measures and places the detail, and the decoded cover updates its layout"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the grid runs its body again when the album's page reaches the detail's slot",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "each of the 24 track columns of the album runs its body again once it knows which rows the scroll shows, and builds those",
                [
                    "VisibleTrackColumn": [.body: 48]
                ]
            ),
        ]
    )
}
