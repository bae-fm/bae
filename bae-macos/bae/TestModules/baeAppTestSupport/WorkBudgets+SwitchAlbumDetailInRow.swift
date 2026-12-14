import BaeKitViews

extension WorkBudgets {
    static let switchAlbumDetailInRowTurns = TurnException(
        interaction: .switchAlbumDetailInRow,
        turns: 4,
        reason:
            "the window lays out after the selection, again when the other album's page is ready, and as the detail takes its height"
    )

    static let switchAlbumDetailInRowExceptions = exceptions(
        of: .switchAlbumDetailInRow,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 3]
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 7, .alignment: 14],
                    "MacAlbumGrid": [.placement: 7, .alignment: 14],
                ]
            ),
            (
                "the grid draws as the other album opens, and again when its page is ready",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 18, .placement: 9, .alignment: 27,
                    ],
                    "MacMainWindowContainer": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowChrome": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowRoot": [.size: 9, .placement: 9],
                ]
            ),
        ]
    )
}
