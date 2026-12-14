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
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 6],
                    "MacIconButton": [.body: 4],
                    "MacQueueRow": [.body: 4],
                    "MacTrackRow": [.body: 4],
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
                        .size: 384, .placement: 192, .alignment: 576,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 192, .alignment: 384,
                    ],
                    "MainWindowChrome": [.placement: 192, .alignment: 384],
                    "MainWindowRoot": [.placement: 192],
                ]
            ),
        ]
    )
}
