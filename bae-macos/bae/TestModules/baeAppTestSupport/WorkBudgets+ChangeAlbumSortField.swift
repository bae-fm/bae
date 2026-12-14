import BaeKitViews

extension WorkBudgets {
    static let changeAlbumSortFieldTurns = TurnException(
        interaction: .changeAlbumSortField,
        turns: 6,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let changeAlbumSortFieldExceptions = exceptions(
        of: .changeAlbumSortField,
        [
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 184, .alignment: 139,
                    ],
                    "MacActivityButton": [.size: 28, .alignment: 24],
                    "MacAvatarButton": [.alignment: 24],
                    "MacIconButton": [.size: 156, .alignment: 115],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 24],
                    "MacSectionTabs": [.alignment: 24],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacVolumeSlider": [.size: 16, .alignment: 26],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 40],
                ]
            ),
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 12, .alignment: 24],
                    "MacAlbumGrid": [.placement: 12, .alignment: 24],
                ]
            ),
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 6],
                    "MacMenuOpener": [.body: 6],
                ]
            ),
            (
                "the heading's controls draw as the choice reaches them, and again as the list's reads answer",
                [
                    "MacCheckbox": [.body: 3],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 5],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 30, .placement: 15, .alignment: 45,
                    ],
                    "MacMainWindowContainer": [
                        .size: 15, .placement: 15, .alignment: 30,
                    ],
                    "MainWindowChrome": [
                        .size: 15, .placement: 15, .alignment: 30,
                    ],
                    "MainWindowRoot": [.size: 15, .placement: 15],
                ]
            ),
            (
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "MacSortPill": [.alignment: 18]
                ]
            ),
        ]
    )
}
