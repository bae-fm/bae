import BaeKitViews

extension WorkBudgets {
    static let playQueuedEntryTurns = TurnException(
        interaction: .playQueuedEntry,
        turns: 8,
        reason:
            "The menu opens and closes, then the playing track, timeline, queue status and rows update in separate turns."
    )

    static let playQueuedEntryExceptions = exceptions(
        of: .playQueuedEntry,
        [
            (
                "Artwork re-evaluates as the queue or reveal installs the view at its new size.",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "The window updates the controls behind the menu or popover when its modal environment changes.",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 9],
                ]
            ),
            (
                "The playing track changes before its new timeline arrives.",
                [
                    "PlaybackProgressView": [.body: 2]
                ]
            ),
            (
                "The queue container re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContainer": [.body: 3]
                ]
            ),
            (
                "The queue pane re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContent": [.body: 3]
                ]
            ),
        ]
    )
}
