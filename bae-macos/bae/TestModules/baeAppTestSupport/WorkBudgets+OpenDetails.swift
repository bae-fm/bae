import BaeKitViews

extension WorkBudgets {
    static let openDetailsTurns = TurnException(
        interaction: .openDetails,
        turns: 9,
        reason:
            "the window lays out again at each step as the Details sheet opens and reads; some runs split the steps over two turns more"
    )

    static let openDetailsExceptions = exceptions(
        of: .openDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the Details sheet opens and reads",
                [
                    "Artwork": [.body: 2],
                    "MacReleaseDetails": [.body: 2],
                    "MacReleaseDetailsContainer": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the Details sheet opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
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
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the Details sheet opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "Artwork": [.alignment: 20],
                    "IconHoverButtonStyle.Hovering": [
                        .size: 428, .alignment: 322,
                    ],
                    "LibraryView": [.placement: 11, .alignment: 22],
                    "LinkedNamesText": [.size: 27, .alignment: 32],
                    "MacActivityButton": [.size: 53, .alignment: 46],
                    "MacAlbumGrid": [.placement: 11, .alignment: 22],
                    "MacAlbumHeader": [.size: 17, .alignment: 22],
                    "MacAvatarButton": [.alignment: 46],
                    "MacButton": [.alignment: 75],
                    "MacCreditSection": [.alignment: 20],
                    "MacDetailsCredits": [.alignment: 22],
                    "MacIconButton": [.size: 375, .alignment: 276],
                    "MacLinkText": [.size: 20, .alignment: 32],
                    "MacMenuOpener": [.alignment: 46],
                    "MacPeopleText": [.size: 20, .alignment: 32],
                    "MacPlayPause": [.size: 72, .alignment: 36],
                    "MacReleaseDetails": [.placement: 8],
                    "MacReleaseDetailsContainer": [.placement: 8],
                    "MacSearchField": [.alignment: 46],
                    "MacSectionTabs": [
                        .size: 20, .placement: 8, .alignment: 46,
                    ],
                    "MacShuffleButton": [.size: 72, .alignment: 36],
                    "MacSiteLinks": [.alignment: 20],
                    "MacTitleBar": [.placement: 8, .alignment: 17],
                    "MacTransport": [.size: 20, .alignment: 22],
                    "MacVolumeSlider": [.size: 39, .alignment: 63],
                    "PlayPauseControl": [.size: 72, .alignment: 36],
                    "SecondaryButtonStyle.Face": [.alignment: 32],
                    "SizedSheet": [.size: 14, .placement: 8, .alignment: 14],
                    "VolumeSliderTrack": [.alignment: 96],
                ]
            ),
        ]
    )
}
