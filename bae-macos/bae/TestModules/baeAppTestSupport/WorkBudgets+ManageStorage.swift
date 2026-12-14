import BaeKitViews

extension WorkBudgets {
    static let manageStorageTurns = TurnException(
        interaction: .manageStorage,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes and the Storage sheet opens and reads; some runs split the steps over two turns more"
    )

    static let manageStorageExceptions = exceptions(
        of: .manageStorage,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 21],
                    "MacCheckbox": [.body: 9],
                    "MacMenuOpener": [.body: 18],
                    "MacSortCriteria": [.body: 9],
                    "MacSortPill": [.body: 9],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the Storage sheet opens and reads",
                [
                    "MacEyebrow": [.body: 3],
                    "MacModalHeader": [.body: 3],
                    "ReleaseStorageSheet": [.body: 3],
                    "SecondaryButtonStyle.Face": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes and the Storage sheet opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the Storage sheet opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "AskingStorageSheet": [.placement: 11, .alignment: 21],
                    "IconHoverButtonStyle.Hovering": [
                        .size: 819, .alignment: 618,
                    ],
                    "LibraryView": [.size: 16, .placement: 16, .alignment: 32],
                    "MacActivityButton": [.size: 114, .alignment: 98],
                    "MacAlbumGrid": [
                        .size: 16, .placement: 16, .alignment: 32,
                    ],
                    "MacAvatarButton": [.size: 19, .alignment: 98],
                    "MacButton": [.size: 49, .alignment: 111],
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
                    "MacStorageChip": [.size: 14],
                    "MacStorageState": [.size: 14],
                    "MacTitleBar": [.size: 21, .placement: 16, .alignment: 37],
                    "MacTransport": [.size: 37, .alignment: 41],
                    "MacVolumeSlider": [.size: 73, .alignment: 118],
                    "PlayPauseControl": [.size: 136, .alignment: 68],
                    "PlaybackProgressView": [.alignment: 23],
                    "ReleaseStorageSheet": [.placement: 11, .alignment: 21],
                    "SecondaryButtonStyle.Face": [.alignment: 21],
                    "SizedSheet": [.size: 21, .placement: 11, .alignment: 21],
                    "StorageWord": [.size: 14],
                    "VolumeSliderTrack": [.alignment: 181],
                ]
            ),
        ]
    )
}
