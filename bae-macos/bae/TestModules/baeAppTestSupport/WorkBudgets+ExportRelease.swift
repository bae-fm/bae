import BaeKitViews

extension WorkBudgets {
    static let exportReleaseTurns = TurnException(
        interaction: .exportRelease,
        turns: 9,
        reason:
            "the window lays out again at each step as the menu closes and the folder panel opens and closes; some runs split the steps over two turns more"
    )

    static let exportReleaseExceptions = exceptions(
        of: .exportRelease,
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
                        .size: 52, .placement: 26, .alignment: 78,
                    ],
                    "MacMainWindowContainer": [
                        .size: 26, .placement: 26, .alignment: 52,
                    ],
                    "MainWindowChrome": [
                        .size: 26, .placement: 26, .alignment: 52,
                    ],
                    "MainWindowRoot": [.size: 26, .placement: 26],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the folder panel opens and closes; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 819, .alignment: 618,
                    ],
                    "LibraryView": [.size: 16, .placement: 16, .alignment: 32],
                    "MacActivityButton": [.size: 114, .alignment: 98],
                    "MacAlbumGrid": [
                        .size: 16, .placement: 16, .alignment: 32,
                    ],
                    "MacAvatarButton": [.size: 19, .alignment: 98],
                    "MacButton": [.size: 19, .alignment: 98],
                    "MacIconButton": [.size: 706, .alignment: 520],
                    "MacMenuOpener": [.size: 19, .alignment: 98],
                    "MacNowPlayingBar": [
                        .size: 19, .placement: 10, .alignment: 23,
                    ],
                    "MacNowPlayingBarContainer": [
                        .size: 14, .placement: 10, .alignment: 19,
                    ],
                    "MacPlayPause": [.size: 136, .alignment: 68],
                    "MacSearchField": [.alignment: 98],
                    "MacSectionTabs": [
                        .size: 41, .placement: 16, .alignment: 98,
                    ],
                    "MacShuffleButton": [.size: 136, .alignment: 68],
                    "MacTitleBar": [.size: 21, .placement: 16, .alignment: 37],
                    "MacTransport": [.size: 37, .alignment: 41],
                    "MacVolumeSlider": [.size: 73, .alignment: 118],
                    "PlayPauseControl": [.size: 136, .alignment: 68],
                    "PlaybackProgressView": [.alignment: 23],
                    "VolumeSliderTrack": [.alignment: 181],
                ]
            ),
        ]
    )
}
