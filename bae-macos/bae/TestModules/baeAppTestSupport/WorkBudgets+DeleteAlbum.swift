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
                        .size: 172, .alignment: 129,
                    ],
                    "MacActivityButton": [.size: 16, .alignment: 14],
                    "MacAvatarButton": [.alignment: 14],
                    "MacButton": [.alignment: 14],
                    "MacIconButton": [.size: 156, .alignment: 115],
                    "MacMenuOpener": [.alignment: 14],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 14],
                    "MacSectionTabs": [.alignment: 14],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacVolumeSlider": [.size: 16, .alignment: 26],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 40],
                ]
            ),
            (
                "the grid draws as the question closes, and again as the album leaves its list",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "the controls draw again as the main window takes the keyboard back from the question",
                [
                    "MacButton": [.body: 4],
                    "MacCheckbox": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 16, .placement: 8, .alignment: 24,
                    ],
                    "MacMainWindowContainer": [.placement: 8, .alignment: 16],
                    "MainWindowChrome": [.placement: 8, .alignment: 16],
                    "MainWindowRoot": [.placement: 8],
                ]
            ),
        ]
    )
}
