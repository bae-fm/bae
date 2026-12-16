import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .showTrackCredits,
        turns: 9,
        reason:
            "the window lays out again at each step as the menu closes and the popover opens and reads the credits; some runs split the steps over two turns more"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .showTrackCredits,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 5],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 5],
                    "MacSortPill": [.body: 5],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the popover opens and reads the credits",
                [
                    "MacTrackCredits": [.body: 4]
                ]
            ),
        ]
    )
}
