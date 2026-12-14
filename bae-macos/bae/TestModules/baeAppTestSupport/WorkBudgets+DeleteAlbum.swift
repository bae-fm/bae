import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumTurns = TurnException(
        interaction: .deleteAlbum,
        turns: 5,
        reason:
            "the window lays out as the question closes, as the delete's write returns and as the grid's reads answer"
    )

    static let deleteAlbumExceptions = exceptions(
        of: .deleteAlbum,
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
                    "MacPlayPause": [.size: 60, .alignment: 30],
                    "MacSearchField": [.alignment: 28],
                    "MacSectionTabs": [.alignment: 28],
                    "MacShuffleButton": [.size: 60, .alignment: 30],
                    "MacVolumeSlider": [.size: 32, .alignment: 52],
                    "PlayPauseControl": [.size: 60, .alignment: 30],
                    "VolumeSliderTrack": [.alignment: 80],
                ]
            ),
            (
                "the grid draws as the question closes, and again as the album leaves its list",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "the controls draw again as the main window takes the keyboard back from the question, and again as the question's sheet leaves that window",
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
                        .size: 24, .placement: 12, .alignment: 36,
                    ],
                    "MacMainWindowContainer": [.placement: 12, .alignment: 24],
                    "MainWindowChrome": [.placement: 12, .alignment: 24],
                    "MainWindowRoot": [.placement: 12],
                ]
            ),
            (
                "the question's sheet leaves the main window, which lays the window out again",
                [
                    "LibraryView": [.placement: 7, .alignment: 14],
                    "MacAlbumGrid": [.placement: 7, .alignment: 14],
                    "MacMainWindowContainer": [.size: 12],
                    "MacNowPlayingBar": [.alignment: 10],
                    "MacSectionTabs": [.size: 12],
                    "MacTitleBar": [.alignment: 10],
                    "MacTransport": [.size: 16, .alignment: 18],
                    "MainWindowChrome": [.size: 12],
                    "MainWindowRoot": [.size: 12],
                    "ModalHosted": [.body: 6],
                    "PlaybackProgressView": [.alignment: 10],
                ]
            ),
        ]
    )
}
