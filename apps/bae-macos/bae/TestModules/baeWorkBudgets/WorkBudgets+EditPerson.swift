import BaeKitViews

extension WorkBudgets {
    static let editPersonTurns = TurnException(
        interaction: .editPerson,
        turns: 8,
        reason:
            "the window lays out again at each step as the editor opens over the window and reads the person's text, pictures and records"
    )

    static let editPersonExceptions = exceptions(
        of: .editPerson,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 23],
                    "MacMenuOpener": [.body: 16],
                    "MacSortCriteria": [.body: 8],
                    "MacSortPill": [.body: 8],
                    "ModalHosted": [.body: 9],
                    "PrimaryButtonStyle.Face": [.body: 3],
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "EditTextsReader": [.body: 2],
                    "MacEditForm": [.body: 3],
                    "MacLinkedRecords": [.body: 2],
                    "MacModalHeader": [.body: 2],
                    "MacPersonEditor": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "PersonPicturesReader": [.body: 2],
                    "SubscriptionReader": [.body: 4],
                ]
            ),
        ]
    )
}
