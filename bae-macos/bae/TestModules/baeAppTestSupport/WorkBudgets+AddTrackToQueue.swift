import BaeKitViews

extension WorkBudgets {
    static let addTrackToQueueTurns = TurnException(
        interaction: .addTrackToQueue,
        turns: 11,
        reason:
            "the window lays out again at each step as the queue gains the tracks and the add badge shows how many; some runs split the steps over two turns more"
    )

    static let addTrackToQueueExceptions = exceptions(
        of: .addTrackToQueue,
        [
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
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 4],
                    "QueueAddBadge": [.body: 2],
                    "QueueTabContainer": [.body: 2],
                ]
            ),
        ]
    )
}
