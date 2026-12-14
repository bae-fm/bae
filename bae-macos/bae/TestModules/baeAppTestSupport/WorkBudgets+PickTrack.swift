import BaeKitViews

extension WorkBudgets {
    static let pickTrackExceptions = exceptions(
        of: .pickTrack,
        [
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the row becomes picked; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 14, .placement: 7, .alignment: 21,
                    ],
                    "MacMainWindowContainer": [.placement: 7, .alignment: 14],
                    "MainWindowChrome": [.placement: 7, .alignment: 14],
                    "MainWindowRoot": [.placement: 7],
                ]
            )
        ]
    )
}
