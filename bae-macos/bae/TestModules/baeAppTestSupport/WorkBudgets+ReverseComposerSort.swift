import BaeKitViews

extension WorkBudgets {
    static let reverseComposerSortTurns = TurnException(
        interaction: .reverseComposerSort,
        turns: 3,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let reverseComposerSortExceptions = exceptions(
        of: .reverseComposerSort,
        [
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 4, .alignment: 8]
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
