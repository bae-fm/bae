extension WorkBudgets {
    static let unheartAlbumOnIphoneTurns = TurnException(
        interaction: .unheartAlbumOnIphone,
        turns: 4,
        reason:
            "The menu closes, the pending heart clears the header, and the read supplies the stored rating."
    )

    static let unheartAlbumOnIphoneExceptions = exceptions(
        of: .unheartAlbumOnIphone,
        [
            (
                "AlbumScreen passes the pending cleared heart to the header and menu and runs again when the write and the rating read update it.",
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
