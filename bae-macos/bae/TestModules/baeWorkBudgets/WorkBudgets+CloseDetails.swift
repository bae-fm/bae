import BaeKitViews

extension WorkBudgets {
    static let closeDetailsTurns = TurnException(
        interaction: .closeDetails,
        turns: 5,
        reason:
            "the window lays out again at each step as the Details sheet closes; some runs split the steps over two turns more"
    )

    static let closeDetailsExceptions = exceptions(
        of: .closeDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the Details sheet closes",
                [
                    "SecondaryButtonStyle.Face": [.body: 2]
                ]
            ),
        ]
    )
}
