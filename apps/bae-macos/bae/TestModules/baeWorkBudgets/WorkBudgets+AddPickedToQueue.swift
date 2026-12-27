import BaeKitViews

extension WorkBudgets {
    static let addPickedToQueueTurns = TurnException(
        interaction: .albumDetail(.addPickedToQueue),
        turns: 180,
        reason:
            "the add badge springs to the new count, and the window lays out on each frame of the spring, which takes 0.75 s at most: 180 frames at 240 a second"
    )

    static let addPickedToQueueExceptions = exceptions(
        of: .albumDetail(.addPickedToQueue),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 5],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 5],
                    "MacSortPill": [.body: 5],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 6],
                    "MacIconButton": [.body: 4],
                    "MacQueueRow": [.body: 4],
                    "QueueEntryRowView": [.body: 4],
                    "MacTrackRow": [.body: 4],
                    "MacPlaybackQueueContainer": [.body: 2],
                    "MacPlaybackQueue": [.body: 2],
                ]
            ),
        ]
    )
}
