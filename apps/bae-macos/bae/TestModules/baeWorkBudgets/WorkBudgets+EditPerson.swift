import BaeKitViews

extension WorkBudgets {
    static let editPersonTurns = TurnException(
        interaction: .editPerson,
        turns: 8,
        reason:
            "the window lays out again at each step as the editor opens over the window and reads the person's text, pictures and records; repeats count 7 or 8 turns"
    )

    static let editPersonExceptions = exceptions(
        of: .editPerson,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 7],
                    "PrimaryButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "EditTextsReader": [.body: 2],
                    "SubscriptionReader": [.body: 3],
                ]
            ),
        ]
    )
}
