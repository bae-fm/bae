extension WorkBudgets {
    static let openListedComposerExceptions = exceptions(
        of: .openListedComposer,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2], "LiveReadContainer": [.body: 5]]
            ),
            (
                "The push draws the new page, followed by the person head and text and sections reads.",
                [
                    "IosDetailScreen": [.body: 2], "IosLibraryScreen": [.body: 2],
                    "IosNavBar": [.body: 3], "IosPersonPage": [.body: 3], "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 2], "PersonPage": [.body: 2],
                ]
            ),
        ]
    )
}
