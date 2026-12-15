import BaeKitViews

extension WorkBudgets {
    static let showRecordingCreditsTurns = TurnException(
        interaction: .showRecordingCredits,
        turns: 6,
        reason:
            "the window lays out as the popover opens and as each of its reads answers; some runs split the steps over a turn more; a ceiling: the highest of the runs, whose counts differ"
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
            (
                "the window's controls run their bodies again as a menu or popover opens over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 6],
                ]
            ),
        ]
    )
}
