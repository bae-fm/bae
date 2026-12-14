import BaeKitViews

extension WorkBudgets {
    static let heartAlbumTurns = TurnException(
        interaction: .heartAlbum,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let heartAlbumExceptions = exceptions(
        of: .heartAlbum,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 13],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 48, .placement: 24, .alignment: 72,
                    ],
                    "MacMainWindowContainer": [
                        .size: 24, .placement: 24, .alignment: 48,
                    ],
                    "MainWindowChrome": [
                        .size: 24, .placement: 24, .alignment: 48,
                    ],
                    "MainWindowRoot": [.size: 24, .placement: 24],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "AlbumDetailView": [.placement: 8],
                    "AlbumExpansionSlot": [.placement: 8, .alignment: 16],
                    "IconHoverButtonStyle.Hovering": [
                        .size: 421, .alignment: 318,
                    ],
                    "LibraryView": [.size: 16, .placement: 16, .alignment: 32],
                    "MacActivityButton": [.size: 64, .alignment: 55],
                    "MacAlbumActions": [.size: 21],
                    "MacAlbumGrid": [
                        .size: 16, .placement: 16, .alignment: 32,
                    ],
                    "MacAlbumHeader": [.size: 16, .placement: 8],
                    "MacAlbumHeaderContainer": [.size: 16, .placement: 8],
                    "MacAlbumPanel": [.placement: 8],
                    "MacAvatarButton": [.alignment: 55],
                    "MacButton": [.alignment: 55],
                    "MacIconButton": [.size: 357, .alignment: 263],
                    "MacMenuOpener": [.alignment: 55],
                    "MacPlayPause": [.size: 69, .alignment: 35],
                    "MacSearchField": [.alignment: 55],
                    "MacSectionTabs": [
                        .size: 23, .placement: 10, .alignment: 55,
                    ],
                    "MacShuffleButton": [.size: 69, .alignment: 35],
                    "MacTitleBar": [.placement: 10, .alignment: 21],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 37, .alignment: 60],
                    "PlayPauseControl": [.size: 69, .alignment: 35],
                    "VolumeSliderTrack": [.alignment: 92],
                ]
            ),
        ]
    )
}
