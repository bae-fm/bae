import BaeKitViews

extension WorkBudgets {
    static let playAlbumNextTurns = TurnException(
        interaction: .albumDetail(.playAlbumNext),
        turns: 180,
        reason:
            "the add badge springs to the new count, and the window lays out on each frame of the spring, which takes 0.75 s at most: 180 frames at 240 a second"
    )

    static let playAlbumNextExceptions = exceptions(
        of: .albumDetail(.playAlbumNext),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 6],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 17],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 11],
                    "MacQueueRow": [.body: 6],
                    "QueueEntryRowView": [.body: 9],
                    "MacTrackRow": [.body: 6],
                    "QueueAddBadge": [.body: 2],
                    "MacPlaybackQueueContainer": [.body: 2],
                    "MacPlaybackQueue": [.body: 2],
                ]
            ),
        ]
    )
}
