import BaeKitViews

extension WorkBudgets {
    static let openHistoryTurns = TurnException(
        interaction: .openHistory,
        turns: 6,
        reason:
            "the window lays out as the menu closes, as the side pane opens, and as the count and the plays answer one at a time; one pass more in some runs, as the menu closes"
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
