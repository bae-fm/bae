import BaeKitViews

extension WorkBudgets {
    static let playFromHistoryMenuTurns = TurnException(
        interaction: .playFromHistoryMenu,
        turns: 0,
        reason: "The fake acknowledges Play without changing playback state"
    )

    static let playFromHistoryMenuExceptions = exceptions(
        of: .playFromHistoryMenu,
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
