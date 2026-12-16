import BaeKitViews

extension WorkBudgets {
    static let showRecordingCreditsTurns = TurnException(
        interaction: .showRecordingCredits,
        turns: 5,
        reason:
            "the window lays out as the popover opens and as each of its reads answers; a ceiling: the highest of the runs, whose counts differ"
    )

    static let showRecordingCreditsExceptions = exceptions(
        of: .showRecordingCredits,
        [
            (
                "the credits draw as the popover opens and as each of its reads answers",
                [
                    "MacTrackCredits": [.body: 3],
                ]
            ),
        ]
    )
}
