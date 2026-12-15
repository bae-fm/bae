import BaeKitViews

extension WorkBudgets {
    static let openDetailsTurns = TurnException(
        interaction: .openDetails,
        turns: 9,
        reason:
            "the window lays out again at each step as the Details sheet opens and reads; some runs split the steps over two turns more"
    )

    static let openDetailsExceptions = exceptions(
        of: .openDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the Details sheet opens and reads",
                [
                    "Artwork": [.body: 2],
                    "MacReleaseDetails": [.body: 2],
                    "MacReleaseDetailsContainer": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 3],
                ]
            ),
        ]
    )
}
