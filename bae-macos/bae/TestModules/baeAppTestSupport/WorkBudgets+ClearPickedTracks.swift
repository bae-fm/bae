import BaeKitViews

extension WorkBudgets {
    static let clearPickedTracksExceptions = exceptions(
        of: .clearPickedTracks,
        [
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the picks clear; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 10, .placement: 5, .alignment: 15,
                    ],
                    "MacMainWindowContainer": [.placement: 5, .alignment: 10],
                    "MainWindowChrome": [.placement: 5, .alignment: 10],
                    "MainWindowRoot": [.placement: 5],
                ]
            )
        ]
    )
}
