extension WorkBudgets {
    static let openBandMemberTurns = TurnException(
        interaction: .openBandMember,
        turns: 8,
        reason:
            "The push draws the member page before the head, text and sections reads fill it in."
    )

    static let openBandMemberExceptions = exceptions(
        of: .openBandMember,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["DetailReadContainer": [.body: 2], "LiveReadContainer": [.body: 5]]
            ),
            (
                "The push draws the member page before the head, text and sections reads fill it in.",
                [
                    "IosDetailScreen": [.body: 2], "IosNavBar": [.body: 4],
                    "IosPersonPage": [.body: 3], "IosScreen": [.body: 2],
                    "IosSwipeBack": [.body: 3], "PersonPage": [.body: 2],
                ]
            ),
        ]
    )
}
