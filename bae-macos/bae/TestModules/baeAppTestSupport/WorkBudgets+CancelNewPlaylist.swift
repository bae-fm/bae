import BaeKitViews

extension WorkBudgets {
    static let cancelNewPlaylistTurns = TurnException(
        interaction: .cancelNewPlaylist,
        turns: 5,
        reason:
            "the window lays out again at each step as the New playlist sheet closes; some runs split the steps over two turns more"
    )

    static let cancelNewPlaylistExceptions = exceptions(
        of: .cancelNewPlaylist,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 12],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "the sheet's views run their bodies again as the New playlist sheet closes",
                [
                    "BoxedField": [.body: 2],
                    "MacFormField": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "NewPlaylistSheet": [.body: 2],
                    "PlaylistFields": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides as the New playlist sheet closes; some runs lay out in a few passes more than others, and the numbers allow for them",
                [
                    "MacMainWindow": [
                        .size: 28, .placement: 14, .alignment: 42,
                    ],
                    "MacMainWindowContainer": [
                        .size: 14, .placement: 14, .alignment: 28,
                    ],
                    "MainWindowChrome": [
                        .size: 14, .placement: 14, .alignment: 28,
                    ],
                    "MainWindowRoot": [.size: 14, .placement: 14],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, as the New playlist sheet closes; some runs lay out in a few passes more than others, and the numbers allow for them",
                [
                    "BoxedField": [.alignment: 10],
                    "IconHoverButtonStyle.Hovering": [
                        .size: 499, .alignment: 376,
                    ],
                    "LibraryView": [.size: 9, .placement: 9, .alignment: 17],
                    "MacActivityButton": [.size: 62, .alignment: 54],
                    "MacAlbumGrid": [.size: 9, .placement: 9, .alignment: 17],
                    "MacAvatarButton": [.size: 12, .alignment: 54],
                    "MacButton": [.size: 12, .alignment: 54],
                    "MacFormField": [.alignment: 14],
                    "MacIconButton": [.size: 437, .alignment: 322],
                    "MacMenuOpener": [.size: 12, .alignment: 54],
                    "MacNowPlayingBar": [
                        .size: 12, .placement: 6, .alignment: 14,
                    ],
                    "MacNowPlayingBarContainer": [
                        .size: 9, .placement: 6, .alignment: 12,
                    ],
                    "MacPlayPause": [.size: 84, .alignment: 42],
                    "MacSearchField": [.alignment: 54],
                    "MacSectionTabs": [
                        .size: 23, .placement: 9, .alignment: 54,
                    ],
                    "MacSegmentedControl": [.alignment: 7],
                    "MacShuffleButton": [.size: 84, .alignment: 42],
                    "MacTitleBar": [.size: 12, .placement: 9, .alignment: 20],
                    "MacTransport": [.size: 23, .alignment: 26],
                    "MacVolumeSlider": [.size: 45, .alignment: 73],
                    "PlayPauseControl": [.size: 84, .alignment: 42],
                    "PlaybackProgressView": [.alignment: 14],
                    "PlaylistFields": [.alignment: 7],
                    "VolumeSliderTrack": [.alignment: 112],
                ]
            ),
        ]
    )
}
