import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 6,
        reason:
            "the library lays out after selection and again when the page is ready. The grid then measures and places the detail, and the decoded cover updates its layout. On the first opening after launch, AppKit can lay the window out after the click in a turn of its own.; a ceiling: the highest of the runs, whose counts differ"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "these views run their bodies again at each step as the page's answers arrive one at a time; a ceiling: the highest of the runs, whose counts differ",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
        ]
    )
}
