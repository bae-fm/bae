extension WorkBudgets {
    static let pickAlbumReleaseExceptions = exceptions(
        of: .pickAlbumRelease,
        [
            (
                "The release choice moves the page and storage reads, which update the header, selected release and menu.",
                [
                    "AlbumOptionsMenu": [.body: 4], "AlbumOptionsMenuFace": [.body: 3],
                    "IosAlbumPageContent": [.body: 4],
                    "AlbumPageHead": [.body: 2],
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 4],
                    "IosMoreMenu": [.body: 3], "IosNavBar": [.body: 4],
                    "IosScreen": [.body: 4],
                ]
            )
        ]
    )
}
