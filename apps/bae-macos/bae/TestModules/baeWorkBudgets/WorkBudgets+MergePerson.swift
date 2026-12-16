import BaeKitViews

extension WorkBudgets {
    static let mergePersonTurns = TurnException(
        interaction: .mergePerson,
        turns: 4,
        reason:
            "the window lays out again at each step as the sheet closes once the write answers"
    )

    static let mergePersonExceptions = exceptions(
        of: .mergePerson,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 13],
                    "MacMenuOpener": [.body: 12],
                    "MacSortCriteria": [.body: 6],
                    "MacSortPill": [.body: 6],
                    "ModalHosted": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 3],
                ]
            )
        ]
    )
}
