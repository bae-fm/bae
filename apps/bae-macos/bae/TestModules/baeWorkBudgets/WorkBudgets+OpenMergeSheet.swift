import BaeKitViews

extension WorkBudgets {
    static let openMergeSheetTurns = TurnException(
        interaction: .openMergeSheet,
        turns: 5,
        reason:
            "the window lays out again at each step as the sheet opens over the window and the finder's list and count answer; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openMergeSheetExceptions = exceptions(
        of: .openMergeSheet,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 21],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "MacMenuOpener": [.body: 16],
                    "MacSortCriteria": [.body: 8],
                    "MacSortPill": [.body: 8],
                    "ModalHosted": [.body: 9],
                ]
            ),
            (
                "the sheet's views run their bodies again as the sheet opens and as each of its reads answers",
                [
                    "BoxedField": [.body: 3],
                    "FieldColumn": [.body: 2],
                    "MacPersonMerge": [.body: 3],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 2],
                ]
            ),
        ]
    )
}
