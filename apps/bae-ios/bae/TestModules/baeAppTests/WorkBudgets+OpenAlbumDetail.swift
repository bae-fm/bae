import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens. The test
/// counts after the fake has handed on the library's first answers, so the
/// counts are the interaction's own.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 9,
        reason:
            "the tap's push, the answers of the page's reads, of its storage read and of the track menu's playlist read, and the covers' decodes lay the window out in turns of their own, and the fake hands the answers on one at a time"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions: [Exception] = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action, when the page's reads answer and when its storage read answers; the screen, its bar and its swipe back run again with it",
                [
                    "AlbumScreen": [.body: 5],
                    "IosDetailScreen": [.body: 5],
                    "IosNavBar": [.body: 5],
                    "IosScreen": [.body: 5],
                    "IosSwipeBack": [.body: 5],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads and its storage read answer, which change what the page, its bar and its More menu show",
                [
                    "AlbumOptionsMenu": [.body: 2],
                    "AlbumPage": [.body: 2],
                    "AlbumReleaseDetailsContainer": [.body: 2],
                    "IosAlbumHeader": [.body: 2],
                    "IosButton": [.body: 2],
                    "IosButtonLabel": [.body: 2],
                    "IosMoreMenu": [.body: 4],
                    "IosPageHead": [.body: 2],
                ]
            ),
            (
                "the view reads on its own, or is built by a view that does, and runs as it is made and again as the read answers",
                [
                    "DetailReadContainer": [.body: 2],
                    "LiveReadContainer": [.body: 2],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the playing bar runs again for its cover and the playing track's values",
                [
                    "Artwork": [.body: 8],
                    "IosNowPlayingBarContainer": [.body: 8],
                ]
            ),
            (
                "the library's screen under the page runs again as the push changes the search values in its environment and as the answers the fake hands on while the page opens reach it; its grid, its tiles, its list state, its Activity button and its person picture run with it",
                [
                    "AlbumGrid": [.body: 4],
                    "AlbumGridContainer": [.body: 4],
                    "IosActivityButton": [.body: 4],
                    "IosActivityButtonContainer": [.body: 4],
                    "IosAlbumGrid": [.body: 4],
                    "IosAlbumTile": [.body: 4],
                    "IosLibraryScreen": [.body: 4],
                    "IosLibraryScreenContainer": [.body: 2],
                    "LibraryListState": [.body: 4],
                    "PaginatedListContainer": [.body: 5],
                    "PersonPictureContainer": [.body: 4],
                ]
            ),
            (
                "the page's container and its track menu's host run as the page is made and again as its reads answer",
                [
                    "AlbumPageContainer": [.body: 2],
                    "IosTrackMenuLayer": [.body: 2],
                    "TrackMenuHost": [.body: 2],
                ]
            ),
        ]
    )
}
