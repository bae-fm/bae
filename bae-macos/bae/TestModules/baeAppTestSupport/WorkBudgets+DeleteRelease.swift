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
                    "MacButton": [.body: 14],
                    "MacCheckbox": [.body: 7],
                    "MacMenuOpener": [.body: 14],
                    "MacSortCriteria": [.body: 7],
                    "MacSortPill": [.body: 7],
                    "ModalHosted": [.body: 9],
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
                        .size: 68, .placement: 34, .alignment: 102,
                    ],
                    "MacMainWindowContainer": [
                        .size: 34, .placement: 34, .alignment: 68,
                    ],
                    "MainWindowChrome": [
                        .size: 34, .placement: 34, .alignment: 68,
                    ],
                    "MainWindowRoot": [.size: 34, .placement: 34],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the alert opens and closes, the release is deleted and the reads answer; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 612, .alignment: 463,
                    ],
                    "LibraryView": [.placement: 24, .alignment: 47],
                    "MacActivityButton": [.size: 99, .alignment: 85],
                    "MacAlbumGrid": [.placement: 24, .alignment: 47],
                    "MacAvatarButton": [.alignment: 85],
                    "MacButton": [.alignment: 85],
                    "MacIconButton": [.size: 514, .alignment: 379],
                    "MacMenuOpener": [.alignment: 85],
                    "MacPlayPause": [.size: 99, .alignment: 50],
                    "MacSearchField": [.alignment: 85],
                    "MacSectionTabs": [
                        .size: 36, .placement: 15, .alignment: 85,
                    ],
                    "MacShuffleButton": [.size: 99, .alignment: 50],
                    "MacTitleBar": [.placement: 15, .alignment: 32],
                    "MacTransport": [.size: 27, .alignment: 30],
                    "MacVolumeSlider": [.size: 53, .alignment: 86],
                    "PlayPauseControl": [.size: 99, .alignment: 50],
                    "VolumeSliderTrack": [.alignment: 132],
                ]
            ),
        ]
    )
}
