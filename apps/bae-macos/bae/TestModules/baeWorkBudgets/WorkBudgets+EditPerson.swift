import BaeKitViews

extension WorkBudgets {
    static let editPersonTurns = TurnException(
        interaction: .personSheet(.editPerson),
        turns: 4,
        reason:
            "the window lays out again at each step as the editor opens over the window and reads the person's text, pictures and records"
    )

    static let editPersonExceptions = exceptions(
        of: .personSheet(.editPerson),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 5]
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "EditTextsReader": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            ),
            (
                "Save turns on as the person's edit text answers",
                [
                    "PersonEditorSave": [.body: 2]
                ]
            ),
        ]
    )

    static let savePersonExceptions = exceptions(
        of: .personSheet(.savePerson),
        [
            (
                "Save turns off as its write starts and on again as the write ends, before the sheet closes",
                [
                    "PersonEditorSave": [.body: 2]
                ]
            )
        ]
    )
}
