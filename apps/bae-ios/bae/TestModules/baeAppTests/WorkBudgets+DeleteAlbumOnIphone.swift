extension WorkBudgets {
    static let deleteAlbumOnIphoneExceptions = exceptions(
        of: .deleteAlbumOnIphone,
        [
            (
                "The confirmation dismisses and updates the album screen that presents it before the successful write closes the page.",
                [
                    "AlbumOptionsMenu": [.body: 2], "AlbumPage": [.body: 2],
                    "AlbumScreen": [.body: 2], "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2], "IosDetailScreen": [.body: 2],
                    "IosMoreMenu": [.body: 2], "IosNavBar": [.body: 2], "IosPageHead": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            ),
            (
                "The pop updates the library screen and the grid’s count and rows change after the delete.",
                ["IosLibraryScreen": [.body: 3], "LibraryListState": [.body: 2]]
            ),
        ]
    )
}
