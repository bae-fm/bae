import BaeKitViews

extension WorkBudgets {
    static let changeArtistSortFieldTurns = TurnException(
        interaction: .changeArtistSortField,
        turns: 3,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )

    static let changeArtistSortFieldExceptions = exceptions(
        of: .changeArtistSortField,
        [
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 184, .alignment: 139,
                    ],
                    "MacActivityButton": [.size: 28, .alignment: 24],
                    "MacAvatarButton": [.alignment: 24],
                    "MacButton": [.alignment: 53],
                    "MacIconButton": [.size: 156, .alignment: 115],
                    "MacMenuOpener": [.alignment: 53],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 24],
                    "MacSectionTabs": [
                        .size: 10, .placement: 4, .alignment: 24,
                    ],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacTitleBar": [.placement: 4, .alignment: 9],
                    "MacTransport": [.size: 8, .alignment: 9],
                    "MacVolumeSlider": [.size: 16, .alignment: 26],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 40],
                ]
            ),
            (
                "the library's heading measures its sort controls in each layout pass, and its stacks ask each for its size and alignment guides",
                [
                    "LibraryHeadingControls": [.size: 7, .alignment: 23],
                    "MacSortCriteria": [.size: 7, .alignment: 23],
                    "MacSortPill": [.size: 10, .alignment: 22],
                    "SortSymbol": [.alignment: 38],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 6, .alignment: 12]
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
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 18, .placement: 9, .alignment: 27,
                    ],
                    "MacMainWindowContainer": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowChrome": [
                        .size: 9, .placement: 9, .alignment: 18,
                    ],
                    "MainWindowRoot": [.size: 9, .placement: 9],
                ]
            ),
            (
                "the heading's controls draw as the choice reaches them, and again as the list's reads answer",
                [
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 5],
                ]
            ),
        ]
    )
}
