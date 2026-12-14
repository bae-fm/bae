import BaeKitViews

extension WorkBudgets {
    static let reverseAlbumSortTurns = TurnException(
        interaction: .reverseAlbumSort,
        turns: 5,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let reverseAlbumSortExceptions = exceptions(
        of: .reverseAlbumSort,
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
                    "LibraryView": [.placement: 7, .alignment: 14],
                    "MacAlbumGrid": [.placement: 7, .alignment: 14],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 18, .placement: 9, .alignment: 27,
                    ],
                    "MacMainWindowContainer": [.placement: 9, .alignment: 18],
                    "MainWindowChrome": [.placement: 9, .alignment: 18],
                    "MainWindowRoot": [.placement: 9],
                ]
            ),
        ]
    )
}
