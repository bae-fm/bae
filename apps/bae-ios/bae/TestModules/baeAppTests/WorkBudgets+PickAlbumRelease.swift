extension WorkBudgets {
    static let pickAlbumReleaseTurns = TurnException(
        interaction: .pickAlbumRelease,
        turns: 5,
        reason:
            "The release choice moves the page’s reads, which replace the header, tracks and storage information."
    )

    static let pickAlbumReleaseExceptions = exceptions(
        of: .pickAlbumRelease,
        [
            (
                "The release choice moves the page and storage reads, which update the header, selected release and menu.",
                [
                    "AlbumOptionsMenu": [.body: 4], "AlbumPage": [.body: 4],
                    "AlbumScreen": [.body: 4], "IosAlbumHeader": [.body: 4],
                    "IosButton": [.body: 4], "IosDetailScreen": [.body: 4],
                    "IosMoreMenu": [.body: 4], "IosNavBar": [.body: 4], "IosPageHead": [.body: 4],
                    "IosPullDownButton": [.body: 4], "IosScreen": [.body: 4],
                ]
            )
        ]
    )
}
