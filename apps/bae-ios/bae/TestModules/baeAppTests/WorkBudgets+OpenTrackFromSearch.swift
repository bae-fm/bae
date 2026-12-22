extension WorkBudgets {
    static let openTrackFromSearchExceptions = exceptions(
        of: .openTrackFromSearch,
        [
            (
                "The storage read updates the release actions once AlbumOptionsMenu is visible",
                ["AlbumOptionsMenu": [.body: 2], "AlbumOptionsMenuFace": [.body: 2]]
            ),
            (
                "The storage read updates IosAlbumPageContent after the release and tracks arrive",
                ["IosAlbumPageContent": [.body: 2]]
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
                "The detail answers update the page's content and what it passes to its bar",
                ["IosDetailScreen": [.body: 3]]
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
