extension WorkBudgets {
    static let closeAlbumByBackButtonExceptions = exceptions(
        of: .closeAlbumByBackButton,
        [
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
