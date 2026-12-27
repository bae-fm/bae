import BaeKitViews

extension WorkBudgets {
    static let cancelWelcomeCodeEntryTurns = TurnException(
        interaction: .welcome(.cancelWelcomeCodeEntry),
        turns: 3,
        reason:
            "the code sheet closes and the library and saved-code listings update the welcome"
    )

    static let cancelWelcomeCodeEntryExceptions = exceptions(
        of: .welcome(.cancelWelcomeCodeEntry),
        [
            (
                "the welcome receives its library and saved-code listings when the sheet closes",
                [
                    "MacWelcomeHome": [.body: 3]
                ]
            ),
            (
                "the logo changes size when the welcome receives the empty library list",
                [
                    "Logo": [.body: 2]
                ]
            ),
        ]
    )
}
