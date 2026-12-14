import BaeKitViews

extension WorkBudgets {
    static let chooseReleaseTurns = TurnException(
        interaction: .chooseRelease,
        turns: 5,
        reason:
            "the window lays out again at each step as the page changes to the other release; some runs split the steps over two turns more"
    )

    static let chooseReleaseExceptions = exceptions(
        of: .chooseRelease,
        [
            (
                "these views run their bodies again at each step as the page changes to the other release",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the page changes to the other release; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 20, .placement: 10, .alignment: 30,
                    ],
                    "MacMainWindowContainer": [
                        .size: 10, .placement: 10, .alignment: 20,
                    ],
                    "MainWindowChrome": [
                        .size: 10, .placement: 10, .alignment: 20,
                    ],
                    "MainWindowRoot": [.size: 10, .placement: 10],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the page changes to the other release; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "AlbumDetailView": [.placement: 6],
                    "AlbumExpansionSlot": [.placement: 6, .alignment: 12],
                    "LibraryView": [.placement: 9, .alignment: 18],
                    "LinkedNamesText": [.size: 12],
                    "MacAlbumGrid": [.placement: 9, .alignment: 18],
                    "MacAlbumPanel": [.placement: 6],
                    "MacHeadArtists": [.size: 12],
                    "MacTrackColumns": [.placement: 6],
                ]
            ),
        ]
    )
}
