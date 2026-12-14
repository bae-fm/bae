import BaeKitViews

extension WorkBudgets {
    static let showTrackCreditsTurns = TurnException(
        interaction: .showTrackCredits,
        turns: 9,
        reason:
            "the window lays out again at each step as the menu closes and the popover opens and reads the credits; some runs split the steps over two turns more"
    )

    static let showTrackCreditsExceptions = exceptions(
        of: .showTrackCredits,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 5],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 5],
                    "MacSortPill": [.body: 5],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the popover opens and reads the credits",
                [
                    "MacTrackCredits": [.body: 3]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the menu closes and the popover opens and reads the credits; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 36, .placement: 18, .alignment: 54,
                    ],
                    "MacMainWindowContainer": [
                        .size: 18, .placement: 18, .alignment: 36,
                    ],
                    "MainWindowChrome": [
                        .size: 18, .placement: 18, .alignment: 36,
                    ],
                    "MainWindowRoot": [.size: 18, .placement: 18],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the menu closes and the popover opens and reads the credits; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 449, .alignment: 340,
                    ],
                    "LibraryView": [.placement: 12, .alignment: 24],
                    "LinkedNamesText": [.alignment: 22],
                    "MacActivityButton": [.size: 75, .alignment: 64],
                    "MacAlbumGrid": [.placement: 12, .alignment: 24],
                    "MacAvatarButton": [.alignment: 64],
                    "MacButton": [.alignment: 64],
                    "MacCreditRow": [.alignment: 33],
                    "MacCreditSection": [.alignment: 33],
                    "MacCreditSections": [.alignment: 33],
                    "MacHairline": [.alignment: 33],
                    "MacIconButton": [.size: 375, .alignment: 276],
                    "MacLinkText": [.alignment: 21],
                    "MacMenuOpener": [.alignment: 64],
                    "MacPeopleText": [.alignment: 22],
                    "MacPlayPause": [.size: 72, .alignment: 36],
                    "MacSearchField": [.alignment: 64],
                    "MacSectionTabs": [
                        .size: 27, .placement: 11, .alignment: 64,
                    ],
                    "MacShuffleButton": [.size: 72, .alignment: 36],
                    "MacTitleBar": [.placement: 11, .alignment: 24],
                    "MacTrackCredits": [
                        .size: 29, .placement: 9, .alignment: 39,
                    ],
                    "MacTransport": [.size: 20, .alignment: 22],
                    "MacVolumeSlider": [.size: 39, .alignment: 63],
                    "PlayPauseControl": [.size: 72, .alignment: 36],
                    "VolumeSliderTrack": [.alignment: 96],
                ]
            ),
        ]
    )
}
