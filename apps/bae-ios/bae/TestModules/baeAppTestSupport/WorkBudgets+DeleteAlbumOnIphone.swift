/// What the person does to delete an album from its page, and how the delete
/// ends.
enum AlbumDeleteInteraction {
    /// Choosing Delete album asks before removing the album.
    case ask
    /// Confirming Delete removes the album and returns to the grid.
    case confirm
    /// Confirming a refused delete keeps the album open and shows Retry.
    case reportFailure
    /// An album delete that ends after the artist page opened over the album
    /// closes the album's page and the artist page.
    case finishUnderArtistPage
}

extension WorkBudgets {
    static let deleteAlbumOnIphoneExceptions = exceptions(
        of: .albumDelete(.confirm),
        [
            (
                "The confirmation dismisses and updates the album screen that presents it before the successful write closes the page.",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumPageContent": [.body: 2],
                    "IosDetailScreen": [.body: 2],
                    "IosScreen": [.body: 2],
                ]
            )
        ]
    )
}
