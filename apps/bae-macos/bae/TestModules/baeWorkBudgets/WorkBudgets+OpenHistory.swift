import BaeKitViews

extension WorkBudgets {
    static let openHistoryTurns = TurnException(
        interaction: .openHistory,
        turns: 5,
        reason:
            "The side pane opens, History receives its count and plays in separate turns, and the covers finish loading"
    )

    static let openHistoryExceptions = exceptions(
        of: .openHistory,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "the pane's content runs its body again as its count and then its plays answer",
                [
                    "HistoryContent": [.body: 2]
                ]
            ),
            (
                "the pane's tabs run their body again as the pane opens on the History tab",
                [
                    "MacSegmentedControl": [.body: 2]
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 5],
                    "MacCheckbox": [.body: 2],
                    "MacMenuOpener": [.body: 5],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
        ]
    )
}
