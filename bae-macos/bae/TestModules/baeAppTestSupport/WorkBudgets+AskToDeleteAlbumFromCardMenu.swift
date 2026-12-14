import BaeKitViews

extension WorkBudgets {
    static let askToDeleteAlbumFromCardMenuExceptions = exceptions(
        of: .askToDeleteAlbumFromCardMenu,
        [
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 344, .alignment: 258,
                    ],
                    "MacActivityButton": [.size: 32, .alignment: 28],
                    "MacAvatarButton": [.alignment: 28],
                    "MacButton": [.alignment: 28],
                    "MacIconButton": [.size: 312, .alignment: 230],
                    "MacMenuOpener": [.alignment: 28],
                    "MacNowPlayingBar": [.alignment: 10],
                    "MacPlayPause": [.size: 60, .alignment: 30],
                    "MacSearchField": [.alignment: 28],
                    "MacSectionTabs": [
                        .size: 12, .placement: 4, .alignment: 28,
                    ],
                    "MacShuffleButton": [.size: 60, .alignment: 30],
                    "MacTitleBar": [.size: 6, .placement: 4, .alignment: 10],
                    "MacTransport": [.size: 16, .alignment: 18],
                    "MacVolumeSlider": [.size: 32, .alignment: 52],
                    "PlayPauseControl": [.size: 60, .alignment: 30],
                    "PlaybackProgressView": [.alignment: 10],
                    "VolumeSliderTrack": [.alignment: 80],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 3, .alignment: 6],
                    "MacAlbumGrid": [.placement: 3, .alignment: 6],
                ]
            ),
            (
                "the controls draw again as the question's window takes the keyboard from the main window, and again as its sheet attaches to that window",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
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
            (
                "the question's sheet attaches to the main window, which lays the window out again",
                [
                    "LibraryView": [.size: 3],
                    "MacAlbumGrid": [.size: 3],
                    "MacAvatarButton": [.size: 8],
                    "MacButton": [.size: 8],
                    "MacMenuOpener": [.size: 8],
                    "MacNowPlayingBar": [.size: 8, .placement: 4],
                    "MacNowPlayingBarContainer": [
                        .size: 6, .placement: 4, .alignment: 8,
                    ],
                    "ModalHosted": [.body: 6],
                    "PlaybackProgressView": [.size: 4, .placement: 2],
                ]
            ),
        ]
    )
}
