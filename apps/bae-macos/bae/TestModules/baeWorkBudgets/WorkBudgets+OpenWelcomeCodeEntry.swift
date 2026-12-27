import BaeKitViews

extension WorkBudgets {
    static let openWelcomeCodeEntryTurns = TurnException(
        interaction: .welcome(.openWelcomeCodeEntry),
        turns: 3,
        reason:
            "the welcome puts the code flow over the chooser, then the sheet lays out and focuses its text field"
    )

    /// The Enter code sheet's field, wherever the sheet opens from.
    static let codeFieldFocus:
        (reason: String, views: [String: [ViewWork: Int]]) = (
            "the code field draws once as SwiftUI makes it and once as focused when the sheet's text view takes the keyboard",
            ["CodeField": [.body: 2]]
        )

    static let openWelcomeCodeEntryExceptions = exceptions(
        of: .welcome(.openWelcomeCodeEntry),
        [
            (
                "the chooser reloads its listings when the code screen presents it as the sheet's background",
                [
                    "Logo": [.body: 2],
                    "MacWelcomeHome": [.body: 3],
                ]
            ),
            codeFieldFocus,
        ]
    )
}
