import BaeKitViews

extension WorkBudgets {
    static let addTrackToQueueTurns = TurnException(
        interaction: .addTrackToQueue,
        turns: 11,
        reason:
            "the window lays out again at each step as the queue gains the tracks and the add badge shows how many; some runs split the steps over two turns more"
    )

    static let addTrackToQueueExceptions = exceptions(
        of: .addTrackToQueue,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as the queue gains the tracks and the add badge shows how many",
                [
                    "Artwork": [.body: 4],
                    "QueueAddBadge": [.body: 2],
                    "QueueTabContainer": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the queue gains the tracks and the add badge shows how many; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the queue gains the tracks and the add badge shows how many; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 412, .alignment: 312,
                    ],
                    "MacActivityButton": [.size: 51, .alignment: 44],
                    "MacAvatarButton": [.alignment: 44],
                    "MacButton": [.alignment: 44],
                    "MacIconButton": [.size: 362, .alignment: 268],
                    "MacMenuOpener": [.alignment: 44],
                    "MacPlayPause": [.size: 69, .alignment: 35],
                    "MacSearchField": [.alignment: 44],
                    "MacSectionTabs": [.size: 19, .alignment: 44],
                    "MacShuffleButton": [.size: 69, .alignment: 35],
                    "MacTitleBar": [.alignment: 17],
                    "MacTransport": [.size: 19, .alignment: 21],
                    "MacVolumeSlider": [.size: 37, .alignment: 60],
                    "PlayPauseControl": [.size: 69, .alignment: 35],
                    "VolumeSliderTrack": [.alignment: 92],
                ]
            ),
        ]
    )
}
