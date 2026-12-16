extension WorkBudgets {
    static let showAlbumsTurns = TurnException(
        interaction: .showAlbums,
        turns: 3,
        reason:
            "The menu changes the list request and the window lays out again when the replacement count and rows answer"
    )

    static let showAlbumsExceptions = exceptions(
        of: .showAlbums,
        [
            (
                "AlbumGrid records the shortest tile so it can size its read window",
                ["AlbumGrid": [.body: 2]]
            ),
            (
                "AlbumGrid records the tile height and rebuilds its grid to fit the read window",
                ["IosAlbumGrid": [.body: 2]]
            ),
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
            (
                "PaginatedListContainer changes its active list when the replacement's first window arrives",
                ["PaginatedListContainer": [.body: 2]]
            ),
        ]
    )
}
