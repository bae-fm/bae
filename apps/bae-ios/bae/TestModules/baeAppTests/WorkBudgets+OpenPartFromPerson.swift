extension WorkBudgets {
    static let openPartFromPersonTurns = TurnException(
        interaction: .openPartFromPerson,
        turns: 5,
        reason:
            "Navigation lays out the person page before the work page shows its title and parts."
    )

    static let openPartFromPersonExceptions = exceptions(
        of: .openPartFromPerson,
        [
            (
                "The push and the parent work’s reads add the title and the rest of the work’s parts in separate turns.",
                [
                    "IosDetailScreen": [.body: 3], "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 4], "WorkPageContainer": [.body: 3],
                ]
            ),
            (
                "The push updates the mini player content attached to the source and destination screens.",
                ["IosNowPlayingBarContainer": [.body: 2]]
            ),
        ]
    )
}
