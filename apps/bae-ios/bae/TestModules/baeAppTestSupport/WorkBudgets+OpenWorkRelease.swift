import BaeKitViews

/// The exceptions to the default budgets for `.openWorkRelease`.
extension WorkBudgets {
    static let openWorkReleaseExceptions: [Exception] = exceptions(
        of: .openWorkRelease,
        [
            (
                "the page's header, its buttons and its entries run as the page is made and again as its head read and its entries read answer",
                [
                    "IosAlbumMenu": [.body: 2], "IosAlbumMenuFace": [.body: 2],
                    "IosAlbumPageContent": [.body: 2],
                ]
            ),
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 3],
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 5],
                    "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "DetailReadContainer": [.body: 2]
                ]
            ),
        ]
    )
}
