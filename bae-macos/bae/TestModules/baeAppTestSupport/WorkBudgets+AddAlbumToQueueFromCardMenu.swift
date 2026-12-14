import BaeKitViews

extension WorkBudgets {
    static let addAlbumToQueueFromCardMenuTurns = TurnException(
        interaction: .addAlbumToQueueFromCardMenu,
        turns: 149,
        reason:
            "the badge that confirms the addition on the queue button comes and goes on an animation, and the window lays out on its frames"
    )

    static let addAlbumToQueueFromCardMenuExceptions = exceptions(
        of: .addAlbumToQueueFromCardMenu,
        [
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 4],
                    "MacMenuOpener": [.body: 4],
                ]
            ),
            (
                "the control draws again when the window's active state changes during the interaction",
                [
                    "MacCheckbox": [.body: 2],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 298, .placement: 149, .alignment: 447,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 149, .alignment: 298,
                    ],
                    "MainWindowChrome": [.placement: 149, .alignment: 298],
                    "MainWindowRoot": [.placement: 149],
                ]
            ),
        ]
    )
}
