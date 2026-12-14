import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumFromPageTurns = TurnException(
        interaction: .deleteAlbumFromPage,
        turns: 15,
        reason:
            "the window lays out again at each step as the alert opens and closes, the album is deleted and the grid closes the page; some runs split the steps over two turns more"
    )

    static let deleteAlbumFromPageExceptions = exceptions(
        of: .deleteAlbumFromPage,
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
                "these views run their bodies again at each step as the alert opens and closes, the album is deleted and the grid closes the page",
                [
                    "AlbumDetailView": [.body: 2],
                    "MacAlbumGrid": [.body: 4],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the alert opens and closes, the album is deleted and the grid closes the page; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the alert opens and closes, the album is deleted and the grid closes the page; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 606, .alignment: 459,
                    ],
                    "LibraryView": [.size: 28, .placement: 28, .alignment: 55],
                    "MacActivityButton": [.size: 98, .alignment: 84],
                    "MacAlbumGrid": [
                        .size: 28, .placement: 28, .alignment: 55,
                    ],
                    "MacAvatarButton": [.alignment: 84],
                    "MacButton": [.alignment: 84],
                    "MacIconButton": [.size: 509, .alignment: 375],
                    "MacMenuOpener": [.alignment: 84],
                    "MacPlayPause": [.size: 98, .alignment: 49],
                    "MacSearchField": [.alignment: 84],
                    "MacSectionTabs": [
                        .size: 35, .placement: 15, .alignment: 84,
                    ],
                    "MacShuffleButton": [.size: 98, .alignment: 49],
                    "MacTitleBar": [.placement: 15, .alignment: 32],
                    "MacTransport": [.size: 27, .alignment: 30],
                    "MacVolumeSlider": [.size: 53, .alignment: 85],
                    "PlayPauseControl": [.size: 98, .alignment: 49],
                    "VolumeSliderTrack": [.alignment: 131],
                ]
            ),
        ]
    )
}
