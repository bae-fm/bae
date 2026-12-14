import BaeKitViews

extension WorkBudgets {
    static let playAlbumNextTurns = TurnException(
        interaction: .playAlbumNext,
        turns: 180,
        reason:
            "the add badge springs to the new count, and the window lays out on each frame of the spring, which takes 0.75 s at most: 180 frames at 240 a second"
    )

    static let playAlbumNextExceptions = exceptions(
        of: .playAlbumNext,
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
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 10],
                    "MacQueueRow": [.body: 6],
                    "MacTrackRow": [.body: 6],
                    "QueueAddBadge": [.body: 2],
                    "QueueSection": [.body: 2],
                    "QueueTabContainer": [.body: 2],
                    "QueueTabContent": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, on every frame of the spring of the add badge",
                [
                    "MacMainWindow": [
                        .size: 388, .placement: 194, .alignment: 582,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 194, .alignment: 388,
                    ],
                    "MainWindowChrome": [.placement: 194, .alignment: 388],
                    "MainWindowRoot": [.placement: 194],
                ]
            ),
        ]
    )
}
