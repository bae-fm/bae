import BaeKitViews

extension WorkBudgets {
    static let playPickedTracksTurns = TurnException(
        interaction: .playPickedTracks,
        turns: 12,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays, and the picks clear; some runs split the steps over two turns more"
    )

    static let playPickedTracksExceptions = exceptions(
        of: .playPickedTracks,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacIconButton": [.body: 6],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays, and the picks clear",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 11],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacQueueRow": [.body: 2],
                    "MacTrackColumns": [.body: 3],
                    "NowPlayingStrip": [.body: 2],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 3],
                    "QueueSection": [.body: 4],
                    "QueueTabContainer": [.body: 4],
                    "QueueTabContent": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as what plays changes, as the track loads and then plays, and the picks clear; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 70, .placement: 35, .alignment: 105,
                    ],
                    "MacMainWindowContainer": [
                        .size: 35, .placement: 35, .alignment: 70,
                    ],
                    "MainWindowChrome": [
                        .size: 35, .placement: 35, .alignment: 70,
                    ],
                    "MainWindowRoot": [.size: 35, .placement: 35],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as what plays changes, as the track loads and then plays, and the picks clear; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 433, .alignment: 329,
                    ],
                    "LibraryView": [.placement: 18, .alignment: 35],
                    "LinkedNamesText": [.size: 27],
                    "MacActivityButton": [.size: 49, .alignment: 42],
                    "MacAlbumGrid": [.placement: 18, .alignment: 35],
                    "MacAvatarButton": [.alignment: 42],
                    "MacButton": [.alignment: 42],
                    "MacHeadArtists": [.size: 27],
                    "MacIconButton": [.size: 384, .alignment: 287],
                    "MacMenuOpener": [.alignment: 42],
                    "MacNowPlayingBar": [.alignment: 20],
                    "MacPlayPause": [.size: 76, .alignment: 39],
                    "MacQueuePanel": [.placement: 13, .alignment: 25],
                    "MacSearchField": [.alignment: 42],
                    "MacSectionTabs": [.alignment: 42],
                    "MacShuffleButton": [.size: 83, .alignment: 42],
                    "MacSidePaneContainer": [.placement: 13, .alignment: 25],
                    "MacTransport": [.size: 21, .alignment: 23],
                    "MacVolumeSlider": [.size: 38, .alignment: 60],
                    "NowPlayingStrip": [.alignment: 66],
                    "PlayPauseControl": [.size: 102, .alignment: 68],
                    "QueueTabContainer": [.placement: 13, .alignment: 49],
                    "QueueTabContent": [.placement: 13, .alignment: 49],
                    "VolumeSliderTrack": [.alignment: 90],
                ]
            ),
        ]
    )
}
