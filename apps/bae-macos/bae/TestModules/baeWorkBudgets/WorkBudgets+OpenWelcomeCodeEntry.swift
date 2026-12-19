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
                ]
            ),
            (
                "the multiline text field takes focus as the sheet appears and updates its boxed chrome during sheet presentation",
                [
                    "BoxedField": [.body: 2]
                ]
            ),
            (
                "the code field draws once as SwiftUI makes it and once as focused when the sheet's text view takes the keyboard; 3 named repeats counted 2 each",
                [
                    "CodeField": [.body: 2]
                ]
            ),
        ]
    )
}
