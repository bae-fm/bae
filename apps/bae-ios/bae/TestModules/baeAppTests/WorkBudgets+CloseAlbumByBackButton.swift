extension WorkBudgets {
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
