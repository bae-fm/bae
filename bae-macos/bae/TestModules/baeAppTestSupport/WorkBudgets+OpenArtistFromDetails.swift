import BaeKitViews

extension WorkBudgets {
    static let openArtistFromDetailsTurns = TurnException(
        interaction: .openArtistFromDetails,
        turns: 13,
        reason:
            "the window lays out again at each step as the sheet closes and the artist's page opens and reads; some runs split the steps over two turns more"
    )

    static let openArtistFromDetailsExceptions = exceptions(
        of: .openArtistFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 7],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 5],
                    "ModalHosted": [.body: 9],
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the artist's page opens and reads",
                [
                    "Artwork": [.body: 8],
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacArtistAlbumTile": [.body: 15],
                    "MacBackButton": [.body: 4],
                    "MacHeadingCount": [.body: 2],
                    "MacLibraryBack": [.body: 4],
                    "MacMoreMenu": [.body: 4],
                    "MacPersonPage": [.body: 4],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                    "StableOptionalText": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the sheet closes and the artist's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 64, .placement: 32, .alignment: 96,
                    ],
                    "MacMainWindowContainer": [
                        .size: 32, .placement: 32, .alignment: 64,
                    ],
                    "MainWindowChrome": [
                        .size: 32, .placement: 32, .alignment: 64,
                    ],
                    "MainWindowRoot": [.size: 32, .placement: 32],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the sheet closes and the artist's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 393, .alignment: 296,
                    ],
                    "LibraryView": [.size: 24, .placement: 24, .alignment: 47],
                    "MacActivityButton": [.size: 49, .alignment: 42],
                    "MacAvatarButton": [.alignment: 42],
                    "MacIconButton": [.size: 346, .alignment: 314],
                    "MacLibraryPage": [.placement: 14, .alignment: 27],
                    "MacMenuOpener": [.alignment: 102],
                    "MacMoreMenu": [.alignment: 82],
                    "MacPersonPage": [.size: 53, .placement: 14],
                    "MacPlayPause": [.size: 67, .alignment: 34],
                    "MacSearchField": [.alignment: 42],
                    "MacSectionTabs": [.alignment: 42],
                    "MacShuffleButton": [.size: 67, .alignment: 34],
                    "MacSiteLinks": [.alignment: 95],
                    "MacTransport": [.alignment: 20],
                    "MacVolumeSlider": [.size: 36, .alignment: 58],
                    "PlayPauseControl": [.size: 67, .alignment: 34],
                    "VolumeSliderTrack": [.alignment: 89],
                ]
            ),
        ]
    )
}
