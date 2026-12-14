import BaeKitViews

extension WorkBudgets {
    static let setPrimaryReleaseTurns = TurnException(
        interaction: .setPrimaryRelease,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let setPrimaryReleaseExceptions = exceptions(
        of: .setPrimaryRelease,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 14],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "AlbumDetailView": [.body: 2],
                    "Artwork": [.body: 2],
                    "LinkedNamesText": [.body: 2],
                    "MacAlbumActions": [.body: 2],
                    "MacAlbumHeader": [.body: 2],
                    "MacAlbumHeaderContainer": [.body: 2],
                    "MacAlbumPanel": [.body: 2],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacTrackColumns": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 44, .placement: 22, .alignment: 66,
                    ],
                    "MacMainWindowContainer": [
                        .size: 22, .placement: 22, .alignment: 44,
                    ],
                    "MainWindowChrome": [
                        .size: 22, .placement: 22, .alignment: 44,
                    ],
                    "MainWindowRoot": [.size: 22, .placement: 22],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 427, .alignment: 322,
                    ],
                    "LibraryView": [.placement: 16, .alignment: 31],
                    "LinkedNamesText": [.size: 19],
                    "MacActivityButton": [.size: 65, .alignment: 56],
                    "MacAlbumGrid": [.placement: 16, .alignment: 31],
                    "MacAvatarButton": [.alignment: 56],
                    "MacButton": [.alignment: 56],
                    "MacHeadArtists": [.size: 19],
                    "MacIconButton": [.size: 362, .alignment: 267],
                    "MacMenuOpener": [.alignment: 56],
                    "MacPlayPause": [.size: 70, .alignment: 35],
                    "MacSearchField": [.alignment: 56],
                    "MacSectionTabs": [
                        .size: 24, .placement: 10, .alignment: 56,
                    ],
                    "MacShuffleButton": [.size: 70, .alignment: 35],
                    "MacTitleBar": [.placement: 10, .alignment: 21],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 38, .alignment: 61],
                    "PlayPauseControl": [.size: 70, .alignment: 35],
                    "VolumeSliderTrack": [.alignment: 93],
                ]
            ),
        ]
    )
}
