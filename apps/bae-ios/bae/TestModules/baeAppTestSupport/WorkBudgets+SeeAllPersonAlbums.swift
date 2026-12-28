extension WorkBudgets {
    static let seeAllPersonAlbumsExceptions = exceptions(
        of: .seeAllPersonAlbums,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "The push draws the section screen, then the head, count and row answers fill its title and album list, in one turn or two.",
                ["IosNavBar": [.body: 4], "IosScreen": [.body: 2], "IosSwipeBack": [.body: 3]]
            ),
            (
                "The list runs before its task opens the read and again when the list becomes available.",
                ["PaginatedListContainer": [.body: 2]]
            ),
            (
                "The section’s list draws no rows before its count answers, then placeholders, then the arriving rows.",
                ["KeptListRows": [.body: 3]]
            ),
            (
                "The Discogs notice under the list learns its page with the rows, so it runs again when they arrive.",
                ["IosListedDiscogsNotice": [.body: 2]]
            ),
        ]
    )
}
