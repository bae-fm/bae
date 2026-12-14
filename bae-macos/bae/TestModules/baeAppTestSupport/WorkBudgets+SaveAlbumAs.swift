import BaeKitViews

extension WorkBudgets {
    static let saveAlbumAsTurns = TurnException(
        interaction: .saveAlbumAs,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes and the folder panel opens and closes; some runs split the steps over two turns more"
    )

    static let saveAlbumAsExceptions = exceptions(
        of: .saveAlbumAs,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 16],
                    "MacCheckbox": [.body: 8],
                    "MacMenuOpener": [.body: 16],
                    "MacSortCriteria": [.body: 8],
                    "MacSortPill": [.body: 8],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes and the folder panel opens and closes; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 54, .placement: 27, .alignment: 81,
                    ],
                    "MacMainWindowContainer": [
                        .size: 27, .placement: 27, .alignment: 54,
                    ],
                    "MainWindowChrome": [
                        .size: 27, .placement: 27, .alignment: 54,
                    ],
                    "MainWindowRoot": [.size: 27, .placement: 27],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the folder panel opens and closes; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 815, .alignment: 615,
                    ],
                    "LibraryView": [.size: 16, .placement: 16, .alignment: 32],
                    "MacActivityButton": [.size: 113, .alignment: 97],
                    "MacAlbumGrid": [
                        .size: 16, .placement: 16, .alignment: 32,
                    ],
                    "MacAvatarButton": [.size: 18, .alignment: 97],
                    "MacButton": [.size: 18, .alignment: 97],
                    "MacIconButton": [.size: 702, .alignment: 518],
                    "MacMenuOpener": [.size: 18, .alignment: 97],
                    "MacNowPlayingBar": [
                        .size: 18, .placement: 9, .alignment: 23,
                    ],
                    "MacNowPlayingBarContainer": [
                        .size: 14, .placement: 9, .alignment: 18,
                    ],
                    "MacPlayPause": [.size: 135, .alignment: 68],
                    "MacSearchField": [.alignment: 97],
                    "MacSectionTabs": [
                        .size: 41, .placement: 16, .alignment: 97,
                    ],
                    "MacShuffleButton": [.size: 135, .alignment: 68],
                    "MacTitleBar": [.size: 21, .placement: 16, .alignment: 36],
                    "MacTransport": [.size: 36, .alignment: 41],
                    "MacVolumeSlider": [.size: 72, .alignment: 117],
                    "PlayPauseControl": [.size: 135, .alignment: 68],
                    "PlaybackProgressView": [.alignment: 23],
                    "VolumeSliderTrack": [.alignment: 180],
                ]
            ),
        ]
    )
}
