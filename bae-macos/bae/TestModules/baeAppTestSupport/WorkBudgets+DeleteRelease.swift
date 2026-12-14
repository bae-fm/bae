import BaeKitViews

extension WorkBudgets {
    static let deleteReleaseTurns = TurnException(
        interaction: .deleteRelease,
        turns: 16,
        reason:
            "the window lays out again at each step as the alert opens and closes, the release is deleted and the reads answer; some runs split the steps over two turns more"
    )

    static let deleteReleaseExceptions = exceptions(
        of: .deleteRelease,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 22],
                    "MacCheckbox": [.body: 11],
                    "MacMenuOpener": [.body: 22],
                    "MacSortCriteria": [.body: 11],
                    "MacSortPill": [.body: 11],
                    "ModalHosted": [.body: 15],
                ]
            ),
            (
                "these views run their bodies again at each step as the alert opens and closes, the release is deleted and the reads answer",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the alert opens and closes, the release is deleted and the reads answer; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 76, .placement: 38, .alignment: 114,
                    ],
                    "MacMainWindowContainer": [
                        .size: 38, .placement: 38, .alignment: 76,
                    ],
                    "MainWindowChrome": [
                        .size: 38, .placement: 38, .alignment: 76,
                    ],
                    "MainWindowRoot": [.size: 38, .placement: 38],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the alert opens and closes, the release is deleted and the reads answer; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 967, .alignment: 728,
                    ],
                    "LibraryView": [.size: 23, .placement: 24, .alignment: 47],
                    "MacActivityButton": [.size: 120, .alignment: 104],
                    "MacAlbumGrid": [
                        .size: 23, .placement: 24, .alignment: 47,
                    ],
                    "MacAvatarButton": [.alignment: 104],
                    "MacButton": [.alignment: 104],
                    "MacIconButton": [.size: 847, .alignment: 625],
                    "MacMenuOpener": [.alignment: 104],
                    "MacNowPlayingBar": [.alignment: 28],
                    "MacPlayPause": [.size: 163, .alignment: 82],
                    "MacSearchField": [.alignment: 104],
                    "MacSectionTabs": [
                        .size: 44, .placement: 15, .alignment: 104,
                    ],
                    "MacShuffleButton": [.size: 163, .alignment: 82],
                    "MacTitleBar": [.placement: 15, .alignment: 38],
                    "MacTransport": [.size: 44, .alignment: 49],
                    "MacVolumeSlider": [.size: 87, .alignment: 142],
                    "PlayPauseControl": [.size: 163, .alignment: 82],
                    "PlaybackProgressView": [.alignment: 28],
                    "VolumeSliderTrack": [.alignment: 218],
                ]
            ),
        ]
    )
}
