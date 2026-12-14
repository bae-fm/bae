import BaeKitViews

extension WorkBudgets {
    static let closeAlbumDetailByCardTurns = TurnException(
        interaction: .closeAlbumDetailByCard,
        turns: 4,
        reason:
            "the window lays out as the album stops being open, as the detail's spring runs and as the detail leaves the grid"
    )

    static let closeAlbumDetailByCardExceptions = exceptions(
        of: .closeAlbumDetailByCard,
        [
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 5, .alignment: 10],
                    "MacAlbumGrid": [.placement: 5, .alignment: 10],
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
                        .size: 12, .placement: 6, .alignment: 18,
                    ],
                    "MacMainWindowContainer": [.placement: 6, .alignment: 12],
                    "MainWindowChrome": [.placement: 6, .alignment: 12],
                    "MainWindowRoot": [.placement: 6],
                ]
            ),
        ]
    )
}
