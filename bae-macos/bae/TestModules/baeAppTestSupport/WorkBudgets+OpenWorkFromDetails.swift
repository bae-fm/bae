import BaeKitViews

extension WorkBudgets {
    static let openWorkFromDetailsTurns = TurnException(
        interaction: .openWorkFromDetails,
        turns: 9,
        reason:
            "the window lays out again at each step as the sheet closes and the work's page opens and reads; some runs split the steps over two turns more"
    )

    static let openWorkFromDetailsExceptions = exceptions(
        of: .openWorkFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 9]
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the work's page opens and reads",
                [
                    "Artwork": [.body: 6],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 4],
                    "MacLibraryBack": [.body: 4],
                    "MacSegmentedControl": [.body: 2],
                    "MacWorkPage": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the sheet closes and the work's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 50, .placement: 25, .alignment: 75,
                    ],
                    "MacMainWindowContainer": [
                        .size: 25, .placement: 25, .alignment: 50,
                    ],
                    "MainWindowChrome": [
                        .size: 25, .placement: 25, .alignment: 50,
                    ],
                    "MainWindowRoot": [.size: 25, .placement: 25],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the sheet closes and the work's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 405, .alignment: 305,
                    ],
                    "LibraryView": [.size: 16, .placement: 16, .alignment: 32],
                    "MacActivityButton": [.size: 50, .alignment: 44],
                    "MacAvatarButton": [.alignment: 44],
                    "MacButton": [.alignment: 48],
                    "MacHeadingCount": [.alignment: 89],
                    "MacIconButton": [.size: 355, .alignment: 262],
                    "MacLibraryRow": [.alignment: 29],
                    "MacLibraryRowButton": [.alignment: 29],
                    "MacLinkText": [.alignment: 12],
                    "MacMenuOpener": [.alignment: 44],
                    "MacNowPlayingBar": [.alignment: 12],
                    "MacPeopleText": [.alignment: 12],
                    "MacPlayPause": [.size: 69, .alignment: 35],
                    "MacSearchField": [.alignment: 44],
                    "MacSectionHeader": [.alignment: 57],
                    "MacSectionTabs": [
                        .size: 19, .placement: 7, .alignment: 44,
                    ],
                    "MacShuffleButton": [.size: 69, .alignment: 35],
                    "MacTitleBar": [.placement: 7, .alignment: 16],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 37, .alignment: 60],
                    "MacWorkDetail": [.alignment: 23],
                    "MacWorkPage": [.size: 24],
                    "PageTrackRow": [.alignment: 29],
                    "PlayPauseControl": [.size: 69, .alignment: 35],
                    "PlaybackProgressView": [.alignment: 12],
                    "StableOptionalText": [.size: 52, .alignment: 80],
                    "VolumeSliderTrack": [.alignment: 91],
                ]
            ),
        ]
    )
}
