import BaeKitViews

extension WorkBudgets {
    static let switchAlbumDetailToAnotherRowTurns = TurnException(
        interaction: .switchAlbumDetailToAnotherRow,
        turns: 6,
        reason:
            "the window lays out after the selection, again when the other album's page is ready, and as the detail takes its height"
    )

    static let switchAlbumDetailToAnotherRowExceptions = exceptions(
        of: .switchAlbumDetailToAnotherRow,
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
                    "LibraryView": [.placement: 8, .alignment: 16],
                    "MacAlbumGrid": [.placement: 8, .alignment: 16],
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
                        .size: 22, .placement: 11, .alignment: 33,
                    ],
                    "MacMainWindowContainer": [.placement: 11, .alignment: 22],
                    "MainWindowChrome": [.placement: 11, .alignment: 22],
                    "MainWindowRoot": [.placement: 11],
                ]
            ),
        ]
    )
}
