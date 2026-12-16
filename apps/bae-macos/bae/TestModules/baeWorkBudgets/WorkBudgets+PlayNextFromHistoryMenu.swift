import BaeKitViews

extension WorkBudgets {
    static let playNextFromHistoryMenuTurns = TurnException(
        interaction: .playNextFromHistoryMenu,
        turns: 1,
        reason: "The queue button shows how many tracks the app added"
    )

    static let playNextFromHistoryMenuExceptions = exceptions(
        of: .playNextFromHistoryMenu,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacMenuOpener": [.body: 8],
                    "ModalHosted": [.body: 8],
                ]
            )
        ]
    )
}
