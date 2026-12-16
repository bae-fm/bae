extension WorkBudgets {
    static let heartAlbumOnIphoneTurns = TurnException(
        interaction: .heartAlbumOnIphone,
        turns: 4,
        reason:
            "The menu closes, the pending heart updates the header, and the read supplies the stored heart."
    )

    static let heartAlbumOnIphoneExceptions = exceptions(
        of: .heartAlbumOnIphone,
        [
            (
                "AlbumScreen passes the pending heart to the header and menu and runs again when the write and the rating read update it.",
                [
                    "AlbumOptionsMenu": [.body: 3], "AlbumPage": [.body: 3],
                    "AlbumScreen": [.body: 3], "IosAlbumHeader": [.body: 3],
                    "IosButton": [.body: 3], "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 3], "IosNavBar": [.body: 3], "IosPageHead": [.body: 3],
                    "IosScreen": [.body: 3],
                ]
            )
        ]
    )
}
