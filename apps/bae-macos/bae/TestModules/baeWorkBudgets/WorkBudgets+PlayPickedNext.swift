import BaeKitViews

extension WorkBudgets {
    static let playPickedNextTurns = TurnException(
        interaction: .playPickedNext,
        turns: 180,
        reason:
            "the add badge springs to the new count, and the window lays out on each frame of the spring, which takes 0.75 s at most: 180 frames at 240 a second"
    )

    static let playPickedNextExceptions = exceptions(
        of: .playPickedNext,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 5],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 5],
                    "MacSortPill": [.body: 5],
                    "ModalHosted": [.body: 13],  // a ceiling: the highest of the runs, whose counts differ
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 7],  // a ceiling: the highest of the runs, whose counts differ
                    "MacIconButton": [.body: 4],
                    "MacQueueRow": [.body: 4],
                    "QueueEntryRowView": [.body: 5],  // a ceiling: the highest of the runs, whose counts differ
                    "MacTrackRow": [.body: 4],
                    "QueueAddBadge": [.body: 2],
                    "QueueTabContainer": [.body: 2],
                    "QueueTabContent": [.body: 2],
                ]
            ),
        ]
    )
}
