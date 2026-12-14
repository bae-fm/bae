import BaeKitViews

extension WorkBudgets {
    static let closeAlbumDetailByButtonTurns = TurnException(
        interaction: .closeAlbumDetailByButton,
        turns: 4,
        reason:
            "the window lays out as the album stops being open, as the detail's spring runs and as the detail leaves the grid"
    )

    static let closeAlbumDetailByButtonExceptions = exceptions(
        of: .closeAlbumDetailByButton,
        [
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 6, .alignment: 12],
                    "MacAlbumGrid": [.placement: 6, .alignment: 12],
                ]
            ),
            (
                "the grid draws as the album stops being open, and again as the closing spring ends and the detail leaves it",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 14, .placement: 7, .alignment: 21,
                    ],
                    "MacMainWindowContainer": [.placement: 7, .alignment: 14],
                    "MainWindowChrome": [.placement: 7, .alignment: 14],
                    "MainWindowRoot": [.placement: 7],
                ]
            ),
        ]
    )
}
