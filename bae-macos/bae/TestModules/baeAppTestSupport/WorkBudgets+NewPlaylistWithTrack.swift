import BaeKitViews

extension WorkBudgets {
    static let newPlaylistWithTrackTurns = TurnException(
        interaction: .newPlaylistWithTrack,
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes and the new playlist sheet opens; some runs split the steps over two turns more"
    )

    static let newPlaylistWithTrackExceptions = exceptions(
        of: .newPlaylistWithTrack,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 36],
                    "MacCheckbox": [.body: 10],
                    "MacMenuOpener": [.body: 20],
                    "MacSortCriteria": [.body: 10],
                    "MacSortPill": [.body: 10],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the new playlist sheet opens",
                [
                    "BoxedField": [.body: 11],
                    "MacFormField": [.body: 11],
                    "MacSegmentedControl": [.body: 9],
                    "MacSheet": [.body: 8],
                    "MacSheetFooter": [.body: 8],
                    "NewPlaylistSheet": [.body: 8],
                    "PlaylistFields": [.body: 8],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes and the new playlist sheet opens; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 56, .placement: 28, .alignment: 84,
                    ],
                    "MacMainWindowContainer": [
                        .size: 28, .placement: 28, .alignment: 56,
                    ],
                    "MainWindowChrome": [
                        .size: 28, .placement: 28, .alignment: 56,
                    ],
                    "MainWindowRoot": [.size: 28, .placement: 28],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the new playlist sheet opens; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "BoxedField": [.size: 43, .placement: 8, .alignment: 87],
                    "IconHoverButtonStyle.Hovering": [
                        .size: 825, .alignment: 623,
                    ],
                    "LibraryView": [.size: 18, .placement: 18, .alignment: 36],
                    "MacActivityButton": [.size: 126, .alignment: 108],
                    "MacAlbumGrid": [
                        .size: 18, .placement: 18, .alignment: 36,
                    ],
                    "MacAvatarButton": [.size: 18, .alignment: 108],
                    "MacButton": [.size: 45, .alignment: 137],
                    "MacFormField": [
                        .size: 53, .placement: 13, .alignment: 138,
                    ],
                    "MacIconButton": [.size: 699, .alignment: 516],
                    "MacMenuOpener": [.size: 18, .alignment: 108],
                    "MacNowPlayingBar": [
                        .size: 18, .placement: 9, .alignment: 23,
                    ],
                    "MacNowPlayingBarContainer": [
                        .size: 14, .placement: 9, .alignment: 18,
                    ],
                    "MacPlayPause": [.size: 135, .alignment: 68],
                    "MacSearchField": [.alignment: 108],
                    "MacSectionTabs": [
                        .size: 45, .placement: 18, .alignment: 108,
                    ],
                    "MacSegmentedControl": [.size: 18, .alignment: 70],
                    "MacSheet": [.size: 20, .placement: 9, .alignment: 28],
                    "MacShuffleButton": [.size: 135, .alignment: 68],
                    "MacTitleBar": [.size: 23, .placement: 18, .alignment: 41],
                    "MacTransport": [.size: 36, .alignment: 41],
                    "MacVolumeSlider": [.size: 72, .alignment: 117],
                    "NewPlaylistSheet": [
                        .size: 20, .placement: 9, .alignment: 28,
                    ],
                    "PlayPauseControl": [.size: 135, .alignment: 68],
                    "PlaybackProgressView": [.alignment: 23],
                    "PlaylistFields": [
                        .size: 33, .placement: 9, .alignment: 71,
                    ],
                    "PrimaryButtonStyle.Face": [.alignment: 15],
                    "SecondaryButtonStyle.Face": [.alignment: 15],
                    "VolumeSliderTrack": [.alignment: 180],
                ]
            ),
        ]
    )
}
