import BaeKitViews

extension WorkBudgets {
    static let addToQueueFromHistoryMenuTurns = TurnException(
        interaction: .addToQueueFromHistoryMenu,
        turns: 5,
        reason:
            "the window lays out as the menu closes and as the core's answer reaches the app; some runs lay out in fewer turns; a ceiling: the highest of the runs, whose counts differ"
    )

    static let addToQueueFromHistoryMenuExceptions = exceptions(
        of: .addToQueueFromHistoryMenu,
        [
            (
                "the pane's plays run their body again as the menu opens and closes over them",
                [
                    "HistoryPlays": [.body: 4],
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 8],
                ]
            ),
        ]
    )
}
