import BaeKitViews

extension WorkBudgets {
    static let closeDetailsTurns = TurnException(
        interaction: .closeDetails,
        turns: 5,
        reason:
            "the window lays out again at each step as the Details sheet closes; some runs split the steps over two turns more"
    )

    static let closeDetailsExceptions = exceptions(
        of: .closeDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the Details sheet closes",
                [
                    "SecondaryButtonStyle.Face": [.body: 2]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the Details sheet closes; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the Details sheet closes; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 454, .alignment: 342,
                    ],
                    "LibraryView": [.size: 7, .placement: 7, .alignment: 13],
                    "LinkedNamesText": [.size: 13, .alignment: 13],
                    "MacActivityButton": [.size: 56, .alignment: 49],
                    "MacAlbumGrid": [.size: 7, .placement: 7, .alignment: 13],
                    "MacAlbumHeader": [.size: 7, .alignment: 9],
                    "MacAvatarButton": [.size: 11, .alignment: 49],
                    "MacButton": [.alignment: 54],
                    "MacCreditSection": [.alignment: 8],
                    "MacDetailsCredits": [.alignment: 9],
                    "MacIconButton": [.size: 398, .alignment: 293],
                    "MacLinkText": [.size: 7, .alignment: 13],
                    "MacMenuOpener": [.size: 11, .alignment: 49],
                    "MacNowPlayingBar": [
                        .size: 11, .placement: 6, .alignment: 13,
                    ],
                    "MacNowPlayingBarContainer": [
                        .size: 8, .placement: 6, .alignment: 11,
                    ],
                    "MacPeopleText": [.size: 9, .alignment: 13],
                    "MacPlayPause": [.size: 77, .alignment: 39],
                    "MacSearchField": [.alignment: 49],
                    "MacSectionTabs": [
                        .size: 21, .placement: 8, .alignment: 49,
                    ],
                    "MacShuffleButton": [.size: 77, .alignment: 39],
                    "MacTitleBar": [.size: 11, .placement: 8, .alignment: 18],
                    "MacTransport": [.size: 21, .alignment: 23],
                    "MacVolumeSlider": [.size: 41, .alignment: 67],
                    "PlayPauseControl": [.size: 77, .alignment: 39],
                    "PlaybackProgressView": [.alignment: 13],
                    "VolumeSliderTrack": [.alignment: 102],
                ]
            ),
        ]
    )
}
