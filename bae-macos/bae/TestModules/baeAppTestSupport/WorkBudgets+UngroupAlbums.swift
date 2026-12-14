import BaeKitViews

extension WorkBudgets {
    static let ungroupAlbumsTurns = TurnException(
        interaction: .ungroupAlbums,
        turns: 5,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let ungroupAlbumsExceptions = exceptions(
        of: .ungroupAlbums,
        [
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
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
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 22, .placement: 11, .alignment: 33,
                    ],
                    "MacMainWindowContainer": [
                        .size: 11, .placement: 11, .alignment: 22,
                    ],
                    "MainWindowChrome": [
                        .size: 11, .placement: 11, .alignment: 22,
                    ],
                    "MainWindowRoot": [.size: 11, .placement: 11],
                ]
            ),
        ]
    )
}
