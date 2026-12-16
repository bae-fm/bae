extension WorkBudgets {
    static let openComposerFromSearchTurns = TurnException(
        interaction: .openComposerFromSearch,
        turns: 8,
        reason:
            "The push lays out the page and its head, text and sections reads arrive on separate turns"
    )

    static let openComposerFromSearchExceptions = exceptions(
        of: .openComposerFromSearch,
        [
            (
                "The detail read runs the container when it starts and updates it when the answer arrives",
                ["DetailReadContainer": [.body: 2]]
            ),
            (
                "The destination and the search bar update their buttons during the push",
                ["IosButton": [.body: 2]]
            ),
            (
                "The detail answers update the page's content and what it passes to its bar",
                ["IosDetailScreen": [.body: 2]]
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
                "The person page inserts content as the head, text and sections arrive",
                ["IosPersonPage": [.body: 3]]
            ),
            (
                "The detail answers update the screen's content and bar",
                ["IosScreen": [.body: 2]]
            ),
            (
                "The push installs the swipe gesture and the detail answers update the screen it wraps",
                ["IosSwipeBack": [.body: 2]]
            ),
            (
                "The text and sections containers start their reads and run again as the answers arrive",
                ["LiveReadContainer": [.body: 5]]
            ),
            (
                "PersonPage first builds the bar and then builds the content when the head read answers",
                ["PersonPage": [.body: 2]]
            ),
        ]
    )
}
