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
                    "MacButton": [.body: 22],
                    "MacCheckbox": [.body: 11],
                    "MacMenuOpener": [.body: 22],
                    "MacSortCriteria": [.body: 11],
                    "MacSortPill": [.body: 11],
                    "ModalHosted": [.body: 15],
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
                        .size: 980, .alignment: 739,
                    ],
                    "LibraryView": [.size: 28, .placement: 28, .alignment: 55],
                    "MacActivityButton": [.size: 133, .alignment: 114],
                    "MacAlbumGrid": [
                        .size: 28, .placement: 28, .alignment: 55,
                    ],
                    "MacAvatarButton": [.alignment: 114],
                    "MacButton": [.alignment: 114],
                    "MacIconButton": [.size: 847, .alignment: 625],
                    "MacMenuOpener": [.alignment: 114],
                    "MacNowPlayingBar": [.alignment: 28],
                    "MacPlayPause": [.size: 163, .alignment: 82],
                    "MacSearchField": [.alignment: 114],
                    "MacSectionTabs": [
                        .size: 48, .placement: 19, .alignment: 114,
                    ],
                    "MacShuffleButton": [.size: 163, .alignment: 82],
                    "MacTitleBar": [.size: 24, .placement: 19, .alignment: 43],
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
