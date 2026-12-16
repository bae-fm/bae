extension WorkBudgets {
    static let closeAlbumByBackButtonTurns = TurnException(
        interaction: .closeAlbumByBackButton,
        turns: 3,
        reason:
            "The pop returns the library to the window, and the grid measures its tiles before fitting its visible rows"
    )

    static let closeAlbumByBackButtonExceptions = exceptions(
        of: .closeAlbumByBackButton,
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
                "The pop restores the library screen and updates the geometry of its large title",
                ["IosLibraryScreen": [.body: 2]]
            ),
            (
                "LibraryListState builds its rows when the list count and visible window answer",
                ["LibraryListState": [.body: 2]]
            ),
        ]
    )
}
