import BaeKitViews

extension WorkBudgets {
    static let openWelcomeCodeEntryTurns = TurnException(
        interaction: .openWelcomeCodeEntry,
        turns: 3,
        reason:
            "the welcome puts the code flow over the chooser, then the sheet lays out and focuses its text field"
    )

    static let openWelcomeCodeEntryExceptions = exceptions(
        of: .openWelcomeCodeEntry,
        [
            (
                "the chooser reloads its listings when the code screen presents it as the sheet's background",
                [
                    "Logo": [.body: 2],
                    "MacWelcomeHome": [.body: 3],
                    "SecondaryButtonStyle.Face": [.body: 3],
                ]
            ),
            (
                "the code screen installs the sheet and its footer, then updates them when the sheet takes focus",
                [
                    "CodeEntryScreen": [.body: 1],
                    "EnterCodeSheet": [.body: 1],
                    "MacButton": [.body: 5],
                    "MacSheet": [.body: 1],
                    "MacSheetFooter": [.body: 1],
                ]
            ),
            (
                "the multiline text field takes focus as the sheet appears and updates its boxed chrome during sheet presentation",
                [
                    "BoxedField": [.body: 2]
                ]
            ),
        ]
    )
}
