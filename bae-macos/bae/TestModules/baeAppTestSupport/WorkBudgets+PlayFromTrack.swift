import BaeKitViews

extension WorkBudgets {
    static let playFromTrackTurns = TurnException(
        interaction: .playFromTrack,
        turns: 8,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays; some runs split the steps over two turns more"
    )

    static let playFromTrackExceptions = exceptions(
        of: .playFromTrack,
        [
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 6],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 3],
                    "MacIconButton": [.body: 4],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    "PlaybackProgressView": [.body: 2],
                    "QueueAddBadge": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 38, .placement: 19, .alignment: 57,
                    ],
                    "MacMainWindowContainer": [
                        .size: 19, .placement: 19, .alignment: 38,
                    ],
                    "MainWindowChrome": [
                        .size: 19, .placement: 19, .alignment: 38,
                    ],
                    "MainWindowRoot": [.size: 19, .placement: 19],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "AlbumDetailView": [.placement: 8],
                    "AlbumExpansionSlot": [.placement: 8, .alignment: 15],
                    "LibraryView": [.size: 11, .placement: 12, .alignment: 24],
                    "LinkedNamesText": [.size: 29, .placement: 8],
                    "MacAlbumGrid": [
                        .size: 11, .placement: 12, .alignment: 24,
                    ],
                    "MacAlbumHeader": [.size: 15, .placement: 8],
                    "MacAlbumHeaderContainer": [.size: 15, .placement: 8],
                    "MacAlbumPanel": [.placement: 8],
                    "MacHeadArtists": [.size: 29, .placement: 8],
                    "MacPlayPause": [.size: 11],
                    "MacShuffleButton": [.size: 11],
                    "PlayPauseControl": [.size: 11],
                ]
            ),
        ]
    )
}
