extension WorkBudgets {
    static let openListedArtistTurns = TurnException(
        interaction: .openListedArtist,
        turns: 12,
        reason:
            "Navigation lays out the artist list before the person page lays out its header, bio and album rows as their reads answer."
    )

    static let openListedArtistExceptions = exceptions(
        of: .openListedArtist,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2], "LiveReadContainer": [.body: 5]]
            ),
            (
                "The push and each of the person header and section reads lay out the page in separate turns.",
                [
                    "IosDetailScreen": [.body: 2], "IosLibraryScreen": [.body: 2],
                    "IosNavBar": [.body: 3], "IosPersonPage": [.body: 3], "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2], "PersonPage": [.body: 2],
                ]
            ),
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 3]]
            ),
            (
                "The section’s list draws placeholders as its count answers and then replaces them with the arriving rows.",
                ["PersonRowList": [.body: 2]]
            ),
        ]
    )
}
