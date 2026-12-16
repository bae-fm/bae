import BaeKitViews

extension WorkBudgets {
    static let cancelPersonEditTurns = TurnException(
        interaction: .cancelPersonEdit,
        turns: 3,
        reason:
            "the window lays out again at each step as the editor closes"
    )

    static let cancelPersonEditExceptions = exceptions(
        of: .cancelPersonEdit,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 12],
                    "MacMenuOpener": [.body: 12],
                    "MacSortCriteria": [.body: 6],
                    "MacSortPill": [.body: 6],
                    "ModalHosted": [.body: 6],
                    "SecondaryButtonStyle.Face": [.body: 2],
                ]
            )
        ]
    )
}
