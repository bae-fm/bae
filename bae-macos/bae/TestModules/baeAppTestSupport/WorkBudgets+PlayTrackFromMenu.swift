import BaeKitViews

extension WorkBudgets {
    static let playTrackFromMenuTurns = TurnException(
        interaction: .playTrackFromMenu,
        turns: 11,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays; some runs split the steps over two turns more"
    )

    static let playTrackFromMenuExceptions = exceptions(
        of: .playTrackFromMenu,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 4],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 6],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 60, .placement: 30, .alignment: 90,
                    ],
                    "MacMainWindowContainer": [
                        .size: 30, .placement: 30, .alignment: 60,
                    ],
                    "MainWindowChrome": [
                        .size: 30, .placement: 30, .alignment: 60,
                    ],
                    "MainWindowRoot": [.size: 30, .placement: 30],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 444, .alignment: 338,
                    ],
                    "LibraryView": [.size: 20, .placement: 20, .alignment: 40],
                    "LinkedNamesText": [.size: 27],
                    "MacActivityButton": [.size: 63, .alignment: 54],
                    "MacAlbumGrid": [
                        .size: 20, .placement: 20, .alignment: 40,
                    ],
                    "MacAvatarButton": [.alignment: 54],
                    "MacButton": [.alignment: 54],
                    "MacHeadArtists": [.size: 27],
                    "MacIconButton": [.size: 382, .alignment: 285],
                    "MacMenuOpener": [.alignment: 54],
                    "MacNowPlayingBar": [.placement: 9, .alignment: 20],
                    "MacNowPlayingBarContainer": [
                        .placement: 9, .alignment: 18,
                    ],
                    "MacPlayPause": [.size: 77, .alignment: 39],
                    "MacSearchField": [.alignment: 54],
                    "MacSectionTabs": [.size: 23, .alignment: 54],
                    "MacShuffleButton": [.size: 77, .alignment: 39],
                    "MacTitleBar": [.alignment: 20],
                    "MacTransport": [.size: 22, .alignment: 24],
                    "MacVolumeSlider": [.size: 38, .alignment: 60],
                    "PlayPauseControl": [.size: 77, .alignment: 39],
                    "PlaybackProgressView": [.alignment: 18],
                    "VolumeSliderTrack": [.alignment: 92],
                ]
            ),
        ]
    )
}
