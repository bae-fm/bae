import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as the album's page comes back, by why.
    static let albumPageReadAgainExceptions: [Exception] = exceptions(
        of: .albumPageReadAgain,
        [
            (
                "the page comes back as its read answers, drops the storage it read before the failure and shows the storage as its new read answers; the screen, its bar, its content and its More menu run each time",
                [
                    "AlbumScreen": [.body: 3],
                    "IosAlbumMenu": [.body: 3], "IosAlbumMenuFace": [.body: 3],
                    "IosAlbumPageContent": [.body: 3],
                    "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 3], "IosNavBar": [.body: 3],
                    "IosScreen": [.body: 3],
                ]
            ),
            (
                "the release details draw their loading state as the page comes back, and then what their read answers",
                ["DetailReadContainer": [.body: 2]]
            ),
        ]
    )
}
