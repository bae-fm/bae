import BaeKitViews

extension WorkBudgets {
    static let addTrackToQueueTurns = TurnException(
        interaction: .albumDetail(.addTrackToQueue),
        turns: 11,
        reason:
            "the window lays out again at each step as the queue gains the tracks and the add badge shows how many; some runs split the steps over two turns more"
    )

    static let addTrackToQueueExceptions = exceptions(
        of: .albumDetail(.addTrackToQueue),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    // a ceiling: the highest of the runs, whose counts differ
                    "ModalHosted": [.body: 10],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 4],
                    "QueueAddBadge": [.body: 2],
                    "MacPlaybackQueueContainer": [.body: 2],
                ]
            ),
            (
                "these views run their bodies again at each step as the page's answers arrive one at a time; a ceiling: the highest of the runs, whose counts differ",
                [
                    "QueueEntryRowView": [.body: 2],
                    "MacPlaybackQueue": [.body: 2],
                ]
            ),
        ]
    )
}
