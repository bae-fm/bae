import BaeKitViews

extension WorkBudgets {
    static let showHistoryOfPersonTurns = TurnException(
        interaction: .showHistoryOfPerson,
        turns: 4,
        reason:
            "the window lays out as the menu closes, as the new choice's count answers and again as its plays answer"
    )

    static let showHistoryOfPersonExceptions = exceptions(
        of: .showHistoryOfPerson,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4],
                ]
            ),
            (
                "these views run their bodies again as the new choice's count and then its plays answer one at a time",
                [
                    "HistoryContent": [.body: 2],
                    "HistoryPlayRow": [.body: 4],
                    "HistoryPlays": [.body: 4],
                    "MacInlineMenu": [.body: 2],
                    "MacQueueSection": [.body: 2],
                    "MacTrackRow": [.body: 4],
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 6],
                    "MacCheckbox": [.body: 2],
                    "MacMenuOpener": [.body: 6],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
        ]
    )
}
