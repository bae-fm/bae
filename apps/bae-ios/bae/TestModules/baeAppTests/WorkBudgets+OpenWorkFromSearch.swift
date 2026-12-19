extension WorkBudgets {
    static let openWorkFromSearchExceptions = exceptions(
        of: .openWorkFromSearch,
        [
            (
                "The detail answers update the page's content and what it passes to its bar",
                ["WorkPageContent": [.body: 3]]
            ),
            (
                "The page's detail answers update the bar's subject and actions",
                ["IosNavBar": [.body: 3]]
            ),
            (
                "The detail answers update the screen's content and bar",
                ["IosScreen": [.body: 3]]
            ),
            (
                "The push installs the swipe gesture and the detail answers update the screen it wraps",
                ["IosSwipeBack": [.body: 2]]
            ),
        ]
    )
}
