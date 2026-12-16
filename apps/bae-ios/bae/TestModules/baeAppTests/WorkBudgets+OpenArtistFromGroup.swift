extension WorkBudgets {
    static let openArtistFromGroupTurns = TurnException(
        interaction: .openArtistFromGroup,
        turns: 7,
        reason:
            "The push lays out the page, then the header, bio and sections arrive in separate reads"
    )

    static let openArtistFromGroupExceptions = exceptions(
        of: .openArtistFromGroup,
        [
            (
                "The push updates the grouped grid and inserts the artwork in the person header",
                ["Artwork": [.body: 3]]
            ),
            (
                "The person head read updates the detail container, its bar and the swipe gesture",
                [
                    "DetailReadContainer": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 3],
                    "PersonPage": [.body: 2],
                ]
            ),
            (
                "The push updates the library underneath the page and places the mini player on the new page",
                ["IosLibraryScreen": [.body: 2], "IosNowPlayingBarContainer": [.body: 2]]
            ),
            (
                "The bio and sections reads fill the page, and the bio measures its text to decide when to show More",
                [
                    "IosListHeading": [.body: 2],
                    "IosPersonBio": [.body: 2],
                    "IosPersonPage": [.body: 3],
                    "LiveReadContainer": [.body: 5],
                ]
            ),
        ]
    )
}
