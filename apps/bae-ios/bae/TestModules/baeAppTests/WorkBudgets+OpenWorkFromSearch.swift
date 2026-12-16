extension WorkBudgets {
    static let openWorkFromSearchTurns = TurnException(
        interaction: .openWorkFromSearch,
        turns: 5,
        reason:
            "The push lays out the destination before the work reads complete and the page lays out its header"
    )

    static let openWorkFromSearchExceptions = exceptions(
        of: .openWorkFromSearch,
        [
            (
                "The destination and the search bar update their buttons during the push",
                ["IosButton": [.body: 2]]
            ),
            (
                "The detail answers update the page's content and what it passes to its bar",
                ["IosDetailScreen": [.body: 3]]
            ),
            (
                "The push updates the library's navigation and focus environment behind the new page",
                ["IosLibraryScreen": [.body: 2]]
            ),
            (
                "The page's detail answers update the bar's subject and actions",
                ["IosNavBar": [.body: 3]]
            ),
            (
                "The navigation updates the mini player's layout as the destination appears",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
            (
                "The detail answers update the screen's content and bar",
                ["IosScreen": [.body: 3]]
            ),
            (
                "The push installs the swipe gesture and the detail answers update the screen it wraps",
                ["IosSwipeBack": [.body: 3]]
            ),
            (
                "WorkPageContainer lays out the opening page before the keyed work reads have answered",
                ["WorkPageContainer": [.body: 3]]
            ),
        ]
    )
}
