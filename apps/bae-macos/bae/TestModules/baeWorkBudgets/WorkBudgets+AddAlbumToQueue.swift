import BaeKitViews

extension WorkBudgets {
    static let addAlbumToQueueTurns = TurnException(
        interaction: .albumDetail(.addAlbumToQueue),
        turns: 180,
        reason:
            "the add badge springs to the new count, and the window lays out on each frame of the spring, which takes 0.75 s at most: 180 frames at 240 a second"
    )

    static let addAlbumToQueueExceptions = exceptions(
        of: .albumDetail(.addAlbumToQueue),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    // a ceiling: the highest of the runs, whose counts differ
                    "ModalHosted": [.body: 16],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 10],
                    "MacIconButton": [.body: 6],
                    "MacQueueRow": [.body: 6],
                    // a ceiling: the highest of the runs, whose counts differ
                    "QueueEntryRowView": [.body: 8],
                    "MacTrackRow": [.body: 6],
                    "MacPlaybackQueueContainer": [.body: 2],
                    "MacPlaybackQueue": [.body: 2],
                ]
            ),
        ]
    )
}
