import BaeKitViews

extension WorkBudgets {
    static let addTrackToPlaylistTurns = TurnException(
        interaction: .addTrackToPlaylist,
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes and the write adds to the playlist; some runs split the steps over two turns more"
    )

    static let addTrackToPlaylistExceptions = exceptions(
        of: .addTrackToPlaylist,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 9],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes and the write adds to the playlist; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 40, .placement: 20, .alignment: 60,
                    ],
                    "MacMainWindowContainer": [
                        .size: 20, .placement: 20, .alignment: 40,
                    ],
                    "MainWindowChrome": [
                        .size: 20, .placement: 20, .alignment: 40,
                    ],
                    "MainWindowRoot": [.size: 20, .placement: 20],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the write adds to the playlist; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 419, .alignment: 316,
                    ],
                    "LibraryView": [.placement: 12, .alignment: 24],
                    "MacActivityButton": [.size: 52, .alignment: 45],
                    "MacAlbumGrid": [.placement: 12, .alignment: 24],
                    "MacAvatarButton": [.alignment: 45],
                    "MacButton": [.alignment: 45],
                    "MacIconButton": [.size: 368, .alignment: 271],
                    "MacMenuOpener": [.alignment: 45],
                    "MacNowPlayingBar": [.alignment: 12],
                    "MacPlayPause": [.size: 71, .alignment: 36],
                    "MacSearchField": [.alignment: 45],
                    "MacSectionTabs": [
                        .size: 19, .placement: 8, .alignment: 45,
                    ],
                    "MacShuffleButton": [.size: 71, .alignment: 36],
                    "MacTitleBar": [.placement: 8, .alignment: 17],
                    "MacTransport": [.size: 19, .alignment: 22],
                    "MacVolumeSlider": [.size: 38, .alignment: 62],
                    "PlayPauseControl": [.size: 71, .alignment: 36],
                    "PlaybackProgressView": [.alignment: 12],
                    "VolumeSliderTrack": [.alignment: 95],
                ]
            ),
        ]
    )
}
