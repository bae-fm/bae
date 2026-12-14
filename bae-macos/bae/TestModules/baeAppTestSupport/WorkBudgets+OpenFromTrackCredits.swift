import BaeKitViews

extension WorkBudgets {
    static let openFromTrackCreditsTurns = TurnException(
        interaction: .openFromTrackCredits,
        turns: 6,
        reason:
            "the window lays out again at each step as the popover closes and the work's page opens and reads; some runs split the steps over two turns more"
    )

    static let openFromTrackCreditsExceptions = exceptions(
        of: .openFromTrackCredits,
        [
            (
                "these views run their bodies again at each step as the popover closes and the work's page opens and reads",
                [
                    "Artwork": [.body: 6],
                    "LibraryView": [.body: 4],
                    "MacBackButton": [.body: 4],
                    "MacLibraryBack": [.body: 4],
                    "MacSegmentedControl": [.body: 2],
                    "MacWorkPage": [.body: 4],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the popover closes and the work's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 34, .placement: 17, .alignment: 51,
                    ],
                    "MacMainWindowContainer": [
                        .size: 17, .placement: 17, .alignment: 34,
                    ],
                    "MainWindowChrome": [
                        .size: 17, .placement: 17, .alignment: 34,
                    ],
                    "MainWindowRoot": [.size: 17, .placement: 17],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the popover closes and the work's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 224, .alignment: 169,
                    ],
                    "LibraryView": [.placement: 8, .alignment: 20],
                    "MacActivityButton": [.size: 34, .alignment: 30],
                    "MacAvatarButton": [.alignment: 30],
                    "MacHeadingCount": [.alignment: 73],
                    "MacIconButton": [.size: 190, .alignment: 140],
                    "MacLibraryRow": [.alignment: 24],
                    "MacLibraryRowButton": [.alignment: 24],
                    "MacMenuOpener": [.alignment: 30],
                    "MacPlayPause": [.size: 37, .alignment: 19],
                    "MacSearchField": [.alignment: 30],
                    "MacSectionHeader": [.alignment: 47],
                    "MacSectionTabs": [
                        .size: 13, .placement: 5, .alignment: 30,
                    ],
                    "MacShuffleButton": [.size: 37, .alignment: 19],
                    "MacTitleBar": [.placement: 5, .alignment: 11],
                    "MacTransport": [.size: 10, .alignment: 11],
                    "MacVolumeSlider": [.size: 20, .alignment: 32],
                    "MacWorkDetail": [.alignment: 19],
                    "MacWorkPage": [.size: 21],
                    "PageTrackRow": [.alignment: 24],
                    "PlayPauseControl": [.size: 37, .alignment: 19],
                    "StableOptionalText": [.size: 44, .alignment: 68],
                    "VolumeSliderTrack": [.alignment: 49],
                ]
            ),
        ]
    )
}
