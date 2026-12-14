import BaeKitViews

extension WorkBudgets {
    static let unheartTrackTurns = TurnException(
        interaction: .unheartTrack,
        turns: 9,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let unheartTrackExceptions = exceptions(
        of: .unheartTrack,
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
                        .size: 42, .placement: 21, .alignment: 63,
                    ],
                    "MacMainWindowContainer": [
                        .size: 21, .placement: 21, .alignment: 42,
                    ],
                    "MainWindowChrome": [
                        .size: 21, .placement: 21, .alignment: 42,
                    ],
                    "MainWindowRoot": [.size: 21, .placement: 21],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes, the write returns and the album's read answers; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 416, .alignment: 313,
                    ],
                    "LibraryView": [.placement: 12, .alignment: 24],
                    "MacActivityButton": [.size: 52, .alignment: 45],
                    "MacAlbumGrid": [.placement: 12, .alignment: 24],
                    "MacAvatarButton": [.alignment: 45],
                    "MacButton": [.alignment: 45],
                    "MacIconButton": [.size: 364, .alignment: 269],
                    "MacMenuOpener": [.alignment: 45],
                    "MacPlayPause": [.size: 70, .alignment: 35],
                    "MacSearchField": [.alignment: 45],
                    "MacSectionTabs": [
                        .size: 19, .placement: 7, .alignment: 45,
                    ],
                    "MacShuffleButton": [.size: 70, .alignment: 35],
                    "MacTitleBar": [.placement: 7, .alignment: 17],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 38, .alignment: 61],
                    "PlayPauseControl": [.size: 70, .alignment: 35],
                    "VolumeSliderTrack": [.alignment: 94],
                ]
            ),
        ]
    )
}
