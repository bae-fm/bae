import BaeKitViews

/// The exceptions to the default budgets for `.openWorkRelease`.
extension WorkBudgets {
    static let openWorkReleaseTurns = TurnException(
        interaction: .openWorkRelease,
        turns: 7,
        reason:
            "the tap's change, the answers of the reads it starts and the covers' decodes lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    static let openWorkReleaseExceptions: [Exception] = exceptions(
        of: .openWorkRelease,
        [
            (
                "the page's header, its buttons and its entries run as the page is made and again as its head read and its entries read answer",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "AlbumReleaseDetailsContainer": [.body: 2],
                    "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2],
                    "IosButtonLabel": [.body: 2],
                    "IosPageHead": [.body: 2],
                ]
            ),
            (
                "the page's screen, its bar, its menu and its swipe back run as the page is made and again as the page's reads answer and as the push settles",
                [
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 4],
                    "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 5],
                    "IosNowPlayingBarContainer": [.body: 2],
                    "IosScreen": [.body: 4],
                    "IosSwipeBack": [.body: 3],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "the container runs as it is made and again as each read it opens answers",
                [
                    "DetailReadContainer": [.body: 3]
                ]
            ),
        ]
    )
}
