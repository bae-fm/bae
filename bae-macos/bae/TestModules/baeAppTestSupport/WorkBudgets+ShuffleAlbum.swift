import BaeKitViews

extension WorkBudgets {
    static let shuffleAlbumTurns = TurnException(
        interaction: .shuffleAlbum,
        turns: 12,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays, with shuffle turned on; some runs split the steps over two turns more"
    )

    static let shuffleAlbumExceptions = exceptions(
        of: .shuffleAlbum,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 7],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays, with shuffle turned on",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 6],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 4],
                    "MacNowPlayingBarContainer": [.body: 4],
                    "MacTrackColumns": [.body: 3],
                    "MacTransport": [.body: 2],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 4],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as what plays changes, as the track loads and then plays, with shuffle turned on; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 62, .placement: 31, .alignment: 93,
                    ],
                    "MacMainWindowContainer": [
                        .size: 31, .placement: 31, .alignment: 62,
                    ],
                    "MainWindowChrome": [
                        .size: 31, .placement: 31, .alignment: 62,
                    ],
                    "MainWindowRoot": [.size: 31, .placement: 31],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as what plays changes, as the track loads and then plays, with shuffle turned on; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 472, .alignment: 361,
                    ],
                    "LibraryView": [.size: 22, .placement: 22, .alignment: 43],
                    "LinkedNamesText": [.size: 27],
                    "MacActivityButton": [.size: 62, .alignment: 54],
                    "MacAlbumGrid": [
                        .size: 22, .placement: 22, .alignment: 43,
                    ],
                    "MacAvatarButton": [.alignment: 54],
                    "MacButton": [.alignment: 54],
                    "MacHeadArtists": [.size: 27],
                    "MacIconButton": [.size: 410, .alignment: 308],
                    "MacMenuOpener": [.alignment: 54],
                    "MacNowPlayingBar": [.placement: 10, .alignment: 23],
                    "MacNowPlayingBarContainer": [
                        .placement: 10, .alignment: 20,
                    ],
                    "MacPlayPause": [.size: 87, .alignment: 45],
                    "MacSearchField": [.alignment: 54],
                    "MacSectionTabs": [
                        .size: 23, .placement: 9, .alignment: 54,
                    ],
                    "MacShuffleButton": [.size: 87, .alignment: 45],
                    "MacTitleBar": [.placement: 9, .alignment: 20],
                    "MacTransport": [.size: 25, .alignment: 27],
                    "MacVolumeSlider": [.size: 38, .alignment: 60],
                    "PlayPauseControl": [.size: 87, .alignment: 45],
                    "PlaybackProgressView": [.alignment: 18],
                    "VolumeSliderTrack": [.alignment: 91],
                ]
            ),
        ]
    )
}
