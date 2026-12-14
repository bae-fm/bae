import BaeKitViews

extension WorkBudgets {
    static let addPickedToPlaylistTurns = TurnException(
        interaction: .addPickedToPlaylist,
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes and the write adds to the playlist; some runs split the steps over two turns more"
    )

    static let addPickedToPlaylistExceptions = exceptions(
        of: .addPickedToPlaylist,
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
                        .size: 38, .placement: 19, .alignment: 57,
                    ],
                    "MacMainWindowContainer": [
                        .size: 19, .placement: 19, .alignment: 38,
                    ],
                    "MainWindowChrome": [
                        .size: 19, .placement: 19, .alignment: 38,
                    ],
                    "MainWindowRoot": [.size: 19, .placement: 19],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the write adds to the playlist; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 409, .alignment: 307,
                    ],
                    "LibraryView": [.size: 11, .placement: 11, .alignment: 22],
                    "MacActivityButton": [.size: 38, .alignment: 34],
                    "MacAlbumGrid": [
                        .size: 11, .placement: 11, .alignment: 22,
                    ],
                    "MacAvatarButton": [.alignment: 34],
                    "MacButton": [.alignment: 34],
                    "MacIconButton": [.size: 371, .alignment: 274],
                    "MacMenuOpener": [.alignment: 34],
                    "MacNowPlayingBar": [.alignment: 12],
                    "MacPlayPause": [.size: 72, .alignment: 36],
                    "MacSearchField": [.alignment: 34],
                    "MacSectionTabs": [.size: 15, .alignment: 34],
                    "MacShuffleButton": [.size: 72, .alignment: 36],
                    "MacTitleBar": [.alignment: 12],
                    "MacTransport": [.size: 19, .alignment: 22],
                    "MacVolumeSlider": [.size: 38, .alignment: 62],
                    "PlayPauseControl": [.size: 72, .alignment: 36],
                    "PlaybackProgressView": [.alignment: 12],
                    "VolumeSliderTrack": [.alignment: 95],
                ]
            ),
        ]
    )
}
