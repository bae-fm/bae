import BaeKitViews

/// The exceptions to the default budgets as an album's detail opens, each the
/// highest count of twenty runs. SwiftUI runs a view's body once for the
/// answers of core that reach it in one turn of the main run loop, and the
/// reads answer in no fixed order, so a count differs between runs by the
/// answers that share a turn.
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
                    "Artwork": [.body: 6],
                    "IosNowPlayingBarContainer": [.body: 7],
                ]
            ),
            (
                "the library's screen under the page runs again as the push changes the search values in its environment",
                [
                    "IosLibraryScreen": [.body: 2]
                ]
            ),
            (
                "in one run of twenty the page's rows run their body a second time when the storage read answers, and the library's sync activity and people reach the screens under the page after the app has read as settled, though each view shows what it showed",
                [
                    "AlbumTrackRow": [.body: 28],
                    "IosActivityButton": [.body: 2],
                    "IosActivityButtonContainer": [.body: 2],
                    "IosBarSubjectTitleContent": [.body: 2],
                    "IosTrackRow": [.body: 28],
                    "PersonPictureContainer": [.body: 2],
                    "TrackRow": [.body: 28],
                ]
            ),
        ]
    )
}
