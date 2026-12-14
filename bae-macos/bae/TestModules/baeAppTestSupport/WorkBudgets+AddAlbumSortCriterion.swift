import BaeKitViews

extension WorkBudgets {
    static let addAlbumSortCriterionTurns = TurnException(
        interaction: .addAlbumSortCriterion,
        turns: 5,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let addAlbumSortCriterionExceptions = exceptions(
        of: .addAlbumSortCriterion,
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
                    "LibraryView": [.placement: 10, .alignment: 20],
                    "MacAlbumGrid": [.placement: 10, .alignment: 20],
                ]
            ),
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 9],
                    "MacMenuOpener": [.body: 9],
                ]
            ),
            (
                "the heading's controls draw as the choice reaches them, and again as the list's reads answer",
                [
                    "MacCheckbox": [.body: 3],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 6],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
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
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "MacSortPill": [.alignment: 24]
                ]
            ),
        ]
    )
}
