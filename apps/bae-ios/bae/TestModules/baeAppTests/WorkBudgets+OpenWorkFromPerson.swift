extension WorkBudgets {
    static let openWorkFromPersonTurns = TurnException(
        interaction: .openWorkFromPerson,
        turns: 5,
        reason:
            "The push and the work’s head and section reads add the title and the work’s rows in separate turns."
    )

    static let openWorkFromPersonExceptions = exceptions(
        of: .openWorkFromPerson,
        [
            (
                "The push and the work’s head and section reads add the title and the work’s rows in separate turns.",
                [
                    "IosDetailScreen": [.body: 2], "IosNavBar": [.body: 4], "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 3], "WorkPageContainer": [.body: 3],
                ]
            )
        ]
    )
}
