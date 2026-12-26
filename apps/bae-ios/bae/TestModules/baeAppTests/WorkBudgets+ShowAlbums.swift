import BaeKitViews

extension WorkBudgets {
    /// The album grid drawn anew, as when its view is chosen, a search closes, or
    /// a page closes that the library opened under, before the grid had drawn.
    static let albumRowsArrival: (reason: String, views: [String: [ViewWork: Int]]) = (
        "the album grid's tiles draw placeholders as its count answers and then the arriving rows",
        ["KeptListRows": [.body: 2]]
    )

    static let showAlbumsExceptions = exceptions(
        of: .showAlbums,
        [
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            albumRowsArrival,
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
