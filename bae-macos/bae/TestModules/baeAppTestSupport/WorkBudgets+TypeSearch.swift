import BaeKitViews

extension WorkBudgets {
    static let typeSearchTurns = TurnException(
        interaction: .typeSearch,
        turns: 5,
        reason:
            "the window lays out as each search answers and as the card measures its results"
    )

    static let typeSearchExceptions = exceptions(
        of: .typeSearch,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 180]
                ]
            ),
            (
                "each typed character starts a search, and the views draw again as each search answers",
                [
                    "ContentSizedScrollView": [.body: 3],
                    "MacButton": [.body: 4],
                    "MacCheckbox": [.body: 2],
                    "MacLibraryRow": [.body: 20],
                    "MacLibraryRowButton": [.body: 30],
                    "MacMainWindow": [.body: 3],
                    "MacMainWindowContainer": [.body: 3],
                    "MacMenuOpener": [.body: 4],
                    "MacSearchCard": [.body: 3],
                    "MacSearchField": [.body: 2],
                    "MacSectionTabs": [.body: 2],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                    "MacTitleBar": [.body: 5],
                    "MacTrackRow": [.body: 100],
                    "PlaybackFailureAlert": [.body: 3],
                    "SearchTrackRow": [.body: 150],
                ]
            ),
            (
                "the results card measures its list to size itself, and its stacks ask the rows for their sizes and alignment guides in each pass",
                [
                    "ContentSizedScrollView": [.alignment: 22],
                    "MacSearchCard": [.alignment: 24],
                    "StableOptionalText": [.size: 100, .alignment: 160],
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 202, .alignment: 155,
                    ],
                    "MacActivityButton": [.size: 46, .alignment: 39],
                    "MacAvatarButton": [.alignment: 39],
                    "MacButton": [.alignment: 39],
                    "MacIconButton": [.size: 156, .alignment: 116],
                    "MacMenuOpener": [.alignment: 39],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 39],
                    "MacSectionTabs": [
                        .size: 14, .placement: 6, .alignment: 39,
                    ],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacTitleBar": [.placement: 7, .alignment: 15],
                    "MacTransport": [.alignment: 9],
                    "MacVolumeSlider": [.size: 16, .alignment: 26],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 40],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 24, .placement: 12, .alignment: 36,
                    ],
                    "MacMainWindowContainer": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowChrome": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowRoot": [.size: 12, .placement: 12],
                ]
            ),
        ]
    )
}
