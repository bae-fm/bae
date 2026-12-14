import BaeKitViews

extension WorkBudgets {
    static let heartTrackTurns = TurnException(
        interaction: .heartTrack,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let heartTrackExceptions = exceptions(
        of: .heartTrack,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 9],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "MacTrackRow": [.body: 3],
                    "TrackRowView": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 46, .placement: 23, .alignment: 69,
                    ],
                    "MacMainWindowContainer": [
                        .size: 23, .placement: 23, .alignment: 46,
                    ],
                    "MainWindowChrome": [
                        .size: 23, .placement: 23, .alignment: 46,
                    ],
                    "MainWindowRoot": [.size: 23, .placement: 23],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 424, .alignment: 320,
                    ],
                    "LibraryView": [.size: 13, .placement: 14, .alignment: 28],
                    "MacActivityButton": [.size: 65, .alignment: 56],
                    "MacAlbumGrid": [
                        .size: 13, .placement: 14, .alignment: 28,
                    ],
                    "MacAvatarButton": [.alignment: 56],
                    "MacButton": [.alignment: 56],
                    "MacIconButton": [.size: 359, .alignment: 265],
                    "MacMenuOpener": [.alignment: 56],
                    "MacPlayPause": [.size: 69, .alignment: 35],
                    "MacSearchField": [.alignment: 56],
                    "MacSectionTabs": [
                        .size: 23, .placement: 10, .alignment: 56,
                    ],
                    "MacShuffleButton": [.size: 69, .alignment: 35],
                    "MacTitleBar": [.placement: 10, .alignment: 21],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 37, .alignment: 60],
                    "PlayPauseControl": [.size: 69, .alignment: 35],
                    "VolumeSliderTrack": [.alignment: 92],
                ]
            ),
        ]
    )
}
