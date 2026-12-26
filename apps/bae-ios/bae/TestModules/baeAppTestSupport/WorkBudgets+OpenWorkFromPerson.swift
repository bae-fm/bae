extension WorkBudgets {
    static let openWorkFromPersonExceptions = exceptions(
        of: .openWorkFromPerson,
        [
            (
                "The push and the work’s head and section reads add the title and the work’s rows in separate turns.",
                [
                    "WorkPageContent": [.body: 3], "IosNavBar": [.body: 4], "IosScreen": [.body: 3],
                    "IosSwipeBack": [.body: 3],
                ]
            )
        ]
    )
}
