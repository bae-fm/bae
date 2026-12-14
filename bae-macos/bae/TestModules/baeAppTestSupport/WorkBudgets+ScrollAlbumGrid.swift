import BaeKitViews

extension WorkBudgets {
    static let scrollAlbumGridExceptions = exceptions(
        of: .scrollAlbumGrid,
        [
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 2, .alignment: 4],
                    "MacAlbumGrid": [.placement: 2, .alignment: 4],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [.size: 6, .placement: 3, .alignment: 9],
                    "MacMainWindowContainer": [
                        .size: 3, .placement: 3, .alignment: 6,
                    ],
                    "MainWindowChrome": [
                        .size: 3, .placement: 3, .alignment: 6,
                    ],
                    "MainWindowRoot": [.size: 3, .placement: 3],
                ]
            ),
        ]
    )
}
