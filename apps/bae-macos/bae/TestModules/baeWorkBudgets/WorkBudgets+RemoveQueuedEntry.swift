import BaeKitViews

extension WorkBudgets {
    static let removeQueuedEntryTurns = TurnException(
        interaction: .removeQueuedEntry,
        turns: 10,
        reason:
            "The menu opens and closes before the queue updates its heading and animates the removed row."
    )

    static let removeQueuedEntryExceptions = exceptions(
        of: .removeQueuedEntry,
        [
            (
                "Artwork re-evaluates as the queue or reveal installs the view at its new size.",
                [
                    "Artwork": [.body: 5]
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
                "The queue container re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContainer": [.body: 2]
                ]
            ),
            (
                "The queue pane re-evaluates when the status and the rows or playing track arrive separately.",
                [
                    "QueueTabContent": [.body: 2]
                ]
            ),
        ]
    )
}
