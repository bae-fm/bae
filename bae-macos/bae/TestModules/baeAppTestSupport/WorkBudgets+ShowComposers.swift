import BaeKitViews

extension WorkBudgets {
    static let showComposersTurns = TurnException(
        interaction: .showComposers,
        turns: 5,
        reason:
            "the window lays out as the view changes, and again as the new view's list and first page answer"
    )

    static let showComposersExceptions = exceptions(
        of: .showComposers,
        [
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "BrowseList": [.body: 2],
                    "LibraryView": [.body: 3],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "BrowseList": [.size: 12],
                    "LibraryView": [.size: 12, .placement: 12, .alignment: 24],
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
                    "MacButton": [.alignment: 58],
                    "MacIconButton": [.size: 156, .alignment: 115],
                    "MacMenuOpener": [.alignment: 58],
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
                    "LibraryHeadingControls": [.alignment: 22],
                    "MacSortCriteria": [.alignment: 22],
                    "MacSortPill": [.size: 9, .alignment: 21],
                    "SortSymbol": [.alignment: 40],
                ]
            ),
            (
                "a button draws again as the click presses it, as its menu opens and closes, and as the choice changes what it shows",
                [
                    "MacButton": [.body: 8],
                    "MacMenuOpener": [.body: 8],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 24, .placement: 12, .alignment: 36,
                    ],
                    "MacMainWindowContainer": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowChrome": [
                        .size: 12, .placement: 12, .alignment: 24,
                    ],
                    "MainWindowRoot": [.size: 12, .placement: 12],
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
