extension WorkBudgets {
    static let openAlbumFromSearchTurns = TurnException(
        interaction: .openAlbumFromSearch,
        turns: 6,
        reason:
            "The push lays out the album screen, then the album, release, tracks and storage answers update its content"
    )

    static let openAlbumFromSearchExceptions = exceptions(
        of: .openAlbumFromSearch,
        [
            (
                "The release storage read changes the actions AlbumOptionsMenu offers",
                ["AlbumOptionsMenu": [.body: 2]]
            ),
            (
                "The release storage read updates AlbumPage after it draws the tracks",
                ["AlbumPage": [.body: 2]]
            ),
            (
                "AlbumScreen builds for the push and updates as the album and release reads answer",
                ["AlbumScreen": [.body: 4]]
            ),
            (
                "The storage answer updates playback controls in the album header",
                ["IosAlbumHeader": [.body: 2]]
            ),
            (
                "The detail builds its buttons as the album and release reads answer",
                ["IosButton": [.body: 4]]
            ),
            (
                "The album and storage answers update the detail screen and what it passes to its bar",
                ["IosDetailScreen": [.body: 3]]
            ),
            (
                "The album push changes search focus and the environment that the library screen reads",
                ["IosLibraryScreen": [.body: 2]]
            ),
            (
                "The release storage answer changes the actions the album menu offers",
                ["IosMoreMenu": [.body: 2]]
            ),
            (
                "The album and storage answers update the bar's subject and menu",
                ["IosNavBar": [.body: 4]]
            ),
            (
                "The release and storage answers update the header's controls",
                ["IosPageHead": [.body: 2]]
            ),
            (
                "The album and storage answers update the screen's content and bar",
                ["IosScreen": [.body: 3]]
            ),
            (
                "The push installs the swipe gesture and the album's read updates the detail it wraps",
                ["IosSwipeBack": [.body: 2]]
            ),
        ]
    )
}
