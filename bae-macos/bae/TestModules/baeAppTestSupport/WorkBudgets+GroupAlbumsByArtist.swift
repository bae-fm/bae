import BaeKitViews

extension WorkBudgets {
    static let groupAlbumsByArtistTurns = TurnException(
        interaction: .groupAlbumsByArtist,
        turns: 6,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let groupAlbumsByArtistExceptions = exceptions(
        of: .groupAlbumsByArtist,
        [
            (
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "AccentCheckboxStyle.Box": [.alignment: 12]
                ]
            ),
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
                        .size: 20, .placement: 10, .alignment: 30,
                    ],
                    "MacMainWindowContainer": [.placement: 10, .alignment: 20],
                    "MainWindowChrome": [.placement: 10, .alignment: 20],
                    "MainWindowRoot": [.placement: 10],
                ]
            ),
        ]
    )
}
