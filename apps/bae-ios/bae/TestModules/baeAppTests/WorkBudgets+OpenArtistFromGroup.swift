extension WorkBudgets {
    static let openArtistFromGroupExceptions = exceptions(
        of: .openArtistFromGroup,
        [
            (
                "The person head read updates the detail container, its bar and the swipe gesture",
                [
                    "DetailReadContainer": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2],
                    "PersonPage": [.body: 2],
                ]
            ),
            (
                "The push updates the library underneath the page",
                ["IosLibraryScreen": [.body: 2]]
            ),
            (
                "The bio and sections reads fill the page, and the bio measures its text to decide when to show More",
                [
                    "IosPersonBio": [.body: 2],
                    "IosPersonPage": [.body: 3],
                    "LiveReadContainer": [.body: 5],
                ]
            ),
        ]
    )
}
