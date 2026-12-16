extension WorkBudgets {
    static let openAlbumFromPersonTurns = TurnException(
        interaction: .openAlbumFromPerson,
        turns: 7,
        reason:
            "The push opens the album page and the album and storage reads fill its header and tracks."
    )

    static let openAlbumFromPersonExceptions = exceptions(
        of: .openAlbumFromPerson,
        [
            (
                "The push opens the album page and the album and storage reads fill its header and tracks.",
                [
                    "AlbumOptionsMenu": [.body: 2], "AlbumPage": [.body: 2],
                    "AlbumScreen": [.body: 4], "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2], "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 2], "IosNavBar": [.body: 5], "IosPageHead": [.body: 2],
                    "IosScreen": [.body: 3], "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2]]
            ),
        ]
    )
}
