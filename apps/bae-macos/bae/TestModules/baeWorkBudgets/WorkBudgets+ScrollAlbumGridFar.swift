import BaeKitViews

/// The exceptions to the default budgets as the grid scrolls far down its list
/// while the side pane opens.
extension WorkBudgets {
    static let scrollAlbumGridFarExceptions = exceptions(
        of: .scrollAlbumGridFarAsSidePaneOpens,
        [
            (
                "the grid holds the rows of the cards it builds one at a time, so core owes a window for each hold, and the grid draws each window the test hands on",
                ["MacAlbumGrid": [.body: 9]]
            )
        ]
    )
}
