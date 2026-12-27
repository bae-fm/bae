import BaeKitViews

extension WorkBudgets {
    static let showRecordingCreditsTurns = TurnException(
        interaction: .personAndWorkPages(.showRecordingCredits),
        turns: 5,
        reason:
            "the menu's panel lays out as it opens, and the windows lay out as the popover takes keyboard focus, then as the credits arrive and the panel fits them"
    )

    static let showRecordingCreditsExceptions = exceptions(
        of: .personAndWorkPages(.showRecordingCredits),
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
