import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens.
extension WorkBudgets {
    static let openAlbumDetailTurns = TurnException(
        interaction: .openAlbumDetail,
        turns: 9,
        reason:
            "the tap's push, the answers of the page's reads, of its storage read and of the track menu's playlist read, and the covers' decodes lay the window out in turns of their own, and core answers the reads in no fixed order"
    )

    /// Each view type over its default as the detail opens, by why.
    static let openAlbumDetailExceptions: [Exception] = exceptions(
        of: .openAlbumDetail,
        [
            (
                "the page's screen runs its body as it is made, when its environment gives it the dismiss action, when the page's reads answer, when its storage read answers and when the track menu's playlist read changes what its rows' menus open; the screen, its bar, its swipe back and the playing bar it builds run again with it",
                [
                    "AlbumScreen": [.body: 6],
                    "IosDetailScreen": [.body: 6],
                    "IosNavBar": [.body: 6],
                    "IosNowPlayingBarContainer": [.body: 9],
                    "IosScreen": [.body: 6],
                    "IosSwipeBack": [.body: 6],
                ]
            ),
            (
                "the view runs as the page is made and again as the page's reads and its storage read answer, which change what the page, its bar and its More menu show",
                [
                    "AlbumOptionsMenu": [.body: 3],
                    "AlbumPage": [.body: 3],
                    "AlbumPageContainer": [.body: 2],
                    "AlbumReleaseDetailsContainer": [.body: 3],
                    "IosAlbumHeader": [.body: 3],
                    "IosBarSubjectTitleContent": [.body: 2],
                    "IosButton": [.body: 3],
                    "IosButtonLabel": [.body: 2],
                    "IosListHeading": [.body: 2],
                    "IosMoreMenu": [.body: 6],
                    "IosPageHead": [.body: 3],
                ]
            ),
            (
                "the view reads on its own, or is built by a view that does, and runs as it is made and again as the read answers",
                [
                    "DetailReadContainer": [.body: 2],
                    "IosTrackMenuLayer": [.body: 2],
                    "LiveReadContainer": [.body: 3],
                    "TrackMenuHost": [.body: 2],
                ]
            ),
            (
                "in some runs the page's rows run their body a second time when the storage read answers, though each row shows what it showed",
                [
                    "AlbumTrackRow": [.body: 28],
                    "IosTrackRow": [.body: 28],
                    "TrackRow": [.body: 28],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the playing bar runs again for its cover and the playing track's values",
                [
                    "Artwork": [.body: 6],
                    "IosNowPlayingBar": [.body: 3],
                ]
            ),
            (
                "the library's screen under the page runs again as the push changes the search values in its environment, and in some runs its grid, its bar's buttons and its playing bar run again too, as the library's people, its sync activity and what plays reach them after the app has read as settled",
                [
                    "AlbumGridContainer": [.body: 4],
                    "Avatar": [.body: 2],
                    "IosActivityButton": [.body: 4],
                    "IosActivityButtonContainer": [.body: 4],
                    "IosLibraryScreen": [.body: 4],
                    "IosLibraryScreenContainer": [.body: 2],
                    "IosPersonMenuButton": [.body: 2],
                    "LibraryListState": [.body: 3],
                    "PaginatedListContainer": [.body: 5],
                    "PersonPictureContainer": [.body: 4],
                ]
            ),
            (
                "SwiftUI's stacks ask each child several times in each turn, and its alignment at every level of the layout above it",
                [
                    "AlbumOptionsMenu": [.alignment: 25],
                    "AlbumPageContainer": [.alignment: 21],
                    "AlbumScreen": [.alignment: 32],
                    "IosDetailScreen": [.alignment: 32],
                    "IosMoreMenu": [.alignment: 27],
                    "IosNavBar": [.size: 26, .alignment: 29],
                    "IosNowPlayingBar": [.alignment: 64],
                    "IosNowPlayingBarContainer": [.alignment: 44],
                    "IosScreen": [.alignment: 32],
                    "LiveReadContainer": [.alignment: 32],
                    "TrackMenuHost": [.alignment: 32],
                ]
            ),
            (
                "in some runs SwiftUI places the view once more than the window has turns in which it lays out",
                [
                    "AlbumPageContainer": [.placement: 10],
                    "AlbumScreen": [.placement: 10],
                    "IosDetailScreen": [.placement: 10],
                    "IosNavBar": [.placement: 8],
                    "IosScreen": [.placement: 10],
                    "LiveReadContainer": [.placement: 10],
                    "TrackMenuHost": [.placement: 10],
                ]
            ),
        ]
    )
}
