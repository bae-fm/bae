import BaeKitViews

extension WorkBudgets {
    static let showRecordingCreditsTurns = TurnException(
        interaction: .showRecordingCredits,
        turns: 4,
        reason:
            "the windows lay out as the popover takes keyboard focus, then as the credits arrive and the panel fits them"
    )

    static let showRecordingCreditsExceptions = exceptions(
        of: .showRecordingCredits,
        [
            (
                "the credits draw as the popover opens and as each of its reads answers",
                [
                    "MacTrackCredits": [.body: 3]
                ]
            )
        ]
    )
}
