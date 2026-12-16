extension WorkBudgets {
    static let openTrackFromSearchTurns = TurnException(
        interaction: .openTrackFromSearch,
        turns: 6,
        reason: "The push lays out the album, scrolls to the track and updates the storage controls"
    )

    static let openTrackFromSearchExceptions = exceptions(
        of: .openTrackFromSearch,
        [
            (
                "The storage read updates the release actions once AlbumOptionsMenu is visible",
                ["AlbumOptionsMenu": [.body: 2]]
            ),
            (
                "The storage read updates AlbumPage after the release and tracks arrive",
                ["AlbumPage": [.body: 2]]
            ),
            (
                "AlbumScreen builds for the push and updates as the album and storage reads answer",
                ["AlbumScreen": [.body: 4]]
            ),
            (
                "The detail read runs the container when it starts and updates it when the answer arrives",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "The storage answer updates the header's controls",
                ["IosAlbumHeader": [.body: 2]]
            ),
            (
                "The destination and the search bar update their buttons during the push",
                ["IosButton": [.body: 4]]
            ),
            (
                "The detail answers update the page's content and what it passes to its bar",
                ["IosDetailScreen": [.body: 3]]
            ),
            (
                "The push updates the library's navigation and focus environment behind the new page",
                ["IosLibraryScreen": [.body: 2]]
            ),
            (
                "The storage answer changes the actions the album menu offers",
                ["IosMoreMenu": [.body: 2]]
            ),
            (
                "The page's detail answers update the bar's subject and actions",
                ["IosNavBar": [.body: 4]]
            ),
            (
                "The detail and storage answers update the album header",
                ["IosPageHead": [.body: 2]]
            ),
            (
                "The detail answers update the screen's content and bar",
                ["IosScreen": [.body: 3]]
            ),
            (
                "The push installs the swipe gesture and the detail answers update the screen it wraps",
                ["IosSwipeBack": [.body: 2]]
            ),
        ]
    )
}
