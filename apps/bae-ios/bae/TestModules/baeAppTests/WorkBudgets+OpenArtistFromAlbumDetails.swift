extension WorkBudgets {
    static let openArtistFromAlbumDetailsExceptions = exceptions(
        of: .openArtistFromAlbumDetails,
        [
            (
                "The artist page and its bar insert the picture space when the head arrives.",
                ["Artwork": [.body: 3]]
            ),
            (
                "The person’s head, text and sections reads each update their containers when their answers arrive.",
                ["DetailReadContainer": [.body: 2], "LiveReadContainer": [.body: 5]]
            ),
            (
                "The push installs the new screen and gesture, and the person head and section answers update the destination and its bar.",
                [
                    "IosDetailScreen": [.body: 3], "IosNavBar": [.body: 4], "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 4],
                ]
            ),
            (
                "The person page builds its header and adds sections as the head, text and section reads answer.",
                [
                    "IosListHeading": [.body: 2], "IosPersonPage": [.body: 3],
                    "PersonPage": [.body: 2],
                ]
            ),
            (
                "The push updates the mini player content attached to the destination.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
