extension WorkBudgets {
    static let openListedComposerTurns = TurnException(
        interaction: .openListedComposer,
        turns: 10,
        reason:
            "Navigation lays out the composer list before the person page lays out its header, text and sections as their reads answer."
    )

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
                    "IosSwipeBack": [.body: 3], "PersonPage": [.body: 2],
                ]
            ),
            (
                "The composer’s section headings appear when the section counts and rows arrive.",
                ["IosListHeading": [.body: 2]]
            ),
            (
                "The push updates the mini player content attached to the source and destination screens.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
