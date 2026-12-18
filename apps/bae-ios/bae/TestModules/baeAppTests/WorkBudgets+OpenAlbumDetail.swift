import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens. The test
/// counts after the fake has handed on the library's first answers, so the
/// counts are the interaction's own.
extension WorkBudgets {
    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions: [Exception] = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action, when the page's reads answer and when its storage read answers; the screen, its bar and its swipe back run again with it",
                [
                    "AlbumScreen": [.body: 4],
                    "IosDetailScreen": [.body: 3],
                    "IosNavBar": [.body: 4],
                    "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 2],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads and its storage read answer, which change what the page, its bar and its More menu show",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2],
                    "IosMoreMenu": [.body: 2],
                    "IosPageHead": [.body: 2],
                ]
            ),
            (
                "the library's screen under the page runs again as the push changes the search values in its environment and as the answers the fake hands on while the page opens reach it",
                [
                    "IosLibraryScreen": [.body: 2]
                ]
            ),
        ]
    )
}
