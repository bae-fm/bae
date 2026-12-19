import BaeKitViews

extension WorkBudgets {
    static let openMergeSheetTurns = TurnException(
        interaction: .openMergeSheet,
        turns: 5,
        reason:
            "the menu's panel lays out as it opens, and the window lays out again at each step as the sheet opens over the window and the finder's list and count answer; repeats count from 4 to 5 turns"
    )

    static let openMergeSheetExceptions = exceptions(
        of: .openMergeSheet,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 4]
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "BoxedField": [.body: 2],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                ]
            ),
        ]
    )
}
