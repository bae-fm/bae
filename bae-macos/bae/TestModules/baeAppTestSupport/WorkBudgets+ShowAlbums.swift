import BaeKitViews

extension WorkBudgets {
    static let showAlbumsExceptions = exceptions(
        of: .showAlbums,
        [
            (
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "AccentCheckboxStyle.Box": [.size: 19, .alignment: 22],
                    "AccentCheckboxStyle.Row": [.size: 13],
                    "MacSortPill": [.alignment: 18],
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 184, .alignment: 139,
                    ],
                    "MacActivityButton": [.size: 28, .alignment: 24],
                    "MacAvatarButton": [.alignment: 24],
                    "MacButton": [.alignment: 50],
                    "MacIconButton": [.size: 156, .alignment: 115],
                    "MacMenuOpener": [.alignment: 50],
                    "MacNowPlayingBar": [.alignment: 5],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 24],
                    "MacSectionTabs": [
                        .size: 10, .placement: 4, .alignment: 24,
                    ],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacTitleBar": [.size: 5, .placement: 4, .alignment: 9],
                    "MacTransport": [.size: 8, .alignment: 9],
                    "MacVolumeSlider": [.size: 16, .alignment: 26],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "PlaybackProgressView": [.alignment: 5],
                    "VolumeSliderTrack": [.alignment: 40],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.size: 5, .placement: 5, .alignment: 10]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 12, .placement: 6, .alignment: 18,
                    ],
                    "MacMainWindowContainer": [
                        .size: 6, .placement: 6, .alignment: 12,
                    ],
                    "MainWindowChrome": [
                        .size: 6, .placement: 6, .alignment: 12,
                    ],
                    "MainWindowRoot": [.size: 6, .placement: 6],
                ]
            ),
        ]
    )
}
