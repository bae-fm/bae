import BaeKitViews

extension WorkBudgets {
    static let removeAlbumSortCriterionTurns = TurnException(
        interaction: .removeAlbumSortCriterion,
        turns: 7,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let removeAlbumSortCriterionExceptions = exceptions(
        of: .removeAlbumSortCriterion,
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
                    "LibraryView": [.placement: 9, .alignment: 18],
                    "MacAlbumGrid": [.placement: 9, .alignment: 18],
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
            (
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "MacSortPill": [.alignment: 13]
                ]
            ),
        ]
    )
}
