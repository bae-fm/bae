import BaeKitViews

extension WorkBudgets {
    static let typeSearchWithNoMatchesTurns = TurnException(
        interaction: .typeSearchWithNoMatches,
        turns: 4,
        reason:
            "the window lays out as each search answers and as the card measures its results"
    )

    static let typeSearchWithNoMatchesExceptions = exceptions(
        of: .typeSearchWithNoMatches,
        [
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 186, .alignment: 141,
                    ],
                    "MacActivityButton": [.size: 34, .alignment: 29],
                    "MacAvatarButton": [.alignment: 29],
                    "MacButton": [.alignment: 29],
                    "MacIconButton": [.size: 152, .alignment: 112],
                    "MacMenuOpener": [.alignment: 29],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 29],
                    "MacSectionTabs": [.alignment: 29],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacTitleBar": [.placement: 5, .alignment: 11],
                    "MacTransport": [.alignment: 9],
                    "MacVolumeSlider": [.size: 14, .alignment: 24],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 38],
                ]
            ),
            (
                "each typed character starts a search, and the views draw again as each search answers",
                [
                    "MacMainWindow": [.body: 2],
                    "MacMainWindowContainer": [.body: 2],
                    "MacSearchCard": [.body: 2],
                    "MacSearchField": [.body: 3],
                    "MacSectionTabs": [.body: 2],
                    "MacTitleBar": [.body: 5],
                    "PlaybackFailureAlert": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 18, .placement: 9, .alignment: 27,
                    ],
                    "MacMainWindowContainer": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowChrome": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowRoot": [.size: 9, .placement: 9],
                ]
            ),
        ]
    )
}
