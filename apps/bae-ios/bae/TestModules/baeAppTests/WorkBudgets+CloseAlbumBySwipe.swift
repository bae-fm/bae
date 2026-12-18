extension WorkBudgets {
    static let closeAlbumBySwipeExceptions = exceptions(
        of: .closeAlbumBySwipe,
        [
            (
                "The pop restores the library screen and updates the geometry of its large title",
                ["IosLibraryScreen": [.body: 2]]
            )
        ]
    )
}
