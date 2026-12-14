import BaeKitViews

extension WorkBudgets {
    static let addAlbumNextFromCardMenuTurns = TurnException(
        interaction: .addAlbumNextFromCardMenu,
        turns: 147,
        reason:
            "the badge that confirms the addition on the queue button comes and goes on an animation, and the window lays out on its frames"
    )

    static let addAlbumNextFromCardMenuExceptions = exceptions(
        of: .addAlbumNextFromCardMenu,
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
                        .size: 294, .placement: 147, .alignment: 441,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 147, .alignment: 294,
                    ],
                    "MainWindowChrome": [.placement: 147, .alignment: 294],
                    "MainWindowRoot": [.placement: 147],
                ]
            ),
        ]
    )
}
