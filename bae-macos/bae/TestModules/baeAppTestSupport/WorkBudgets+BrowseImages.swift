import BaeKitViews

extension WorkBudgets {
    static let browseImagesTurns = TurnException(
        interaction: .browseImages,
        turns: 9,
        reason:
            "the window lays out again at each step as the pictures open over the window and the shown one loads; some runs split the steps over two turns more"
    )

    static let browseImagesExceptions = exceptions(
        of: .browseImages,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the pictures open over the window and the shown one loads",
                [
                    "LightboxLayer": [.body: 4]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the pictures open over the window and the shown one loads; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the pictures open over the window and the shown one loads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 447, .alignment: 339,
                    ],
                    "LibraryView": [.placement: 9, .alignment: 17],
                    "MacActivityButton": [.size: 68, .alignment: 59],
                    "MacAlbumGrid": [.placement: 9, .alignment: 17],
                    "MacAvatarButton": [.alignment: 59],
                    "MacButton": [.alignment: 59],
                    "MacIconButton": [.size: 379, .alignment: 281],
                    "MacMenuOpener": [.alignment: 59],
                    "MacPlayPause": [.size: 73, .alignment: 37],
                    "MacSearchField": [.alignment: 59],
                    "MacSectionTabs": [
                        .size: 25, .placement: 10, .alignment: 59,
                    ],
                    "MacShuffleButton": [.size: 73, .alignment: 37],
                    "MacTitleBar": [.placement: 10, .alignment: 22],
                    "MacTransport": [.size: 20, .alignment: 22],
                    "MacVolumeSlider": [.size: 39, .alignment: 64],
                    "PlayPauseControl": [.size: 73, .alignment: 37],
                    "VolumeSliderTrack": [.alignment: 98],
                ]
            ),
        ]
    )
}
