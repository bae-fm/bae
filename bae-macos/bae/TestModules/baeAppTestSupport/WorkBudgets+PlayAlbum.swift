import BaeKitViews

extension WorkBudgets {
    static let playAlbumTurns = TurnException(
        interaction: .playAlbum,
        turns: 8,
        reason:
            "the window lays out again at each step as what plays changes, as the track loads and then plays; some runs split the steps over two turns more"
    )

    static let playAlbumExceptions = exceptions(
        of: .playAlbum,
        [
            (
                "these views run their bodies again at each step as what plays changes, as the track loads and then plays",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 7],
                    "LinkedNamesText": [.body: 3],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    "MacButton": [.body: 9],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 3],
                    "MacIconButton": [.body: 5],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 3],
                    "MacNowPlayingBar": [.body: 3],
                    "MacNowPlayingBarContainer": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                    "PlaybackProgressView": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "QueueAddBadge": [.body: 3],
                    "ShadowedFace": [.body: 3],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 44, .placement: 22, .alignment: 66,
                    ],
                    "MacMainWindowContainer": [
                        .size: 22, .placement: 22, .alignment: 44,
                    ],
                    "MainWindowChrome": [
                        .size: 22, .placement: 22, .alignment: 44,
                    ],
                    "MainWindowRoot": [.size: 22, .placement: 22],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as what plays changes, as the track loads and then plays; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "AlbumDetailView": [.placement: 9],
                    "AlbumExpansionSlot": [.placement: 9, .alignment: 17],
                    "LibraryView": [.size: 13, .placement: 13, .alignment: 26],
                    "LinkedNamesText": [.size: 28, .placement: 7],
                    "MacAlbumGrid": [
                        .size: 13, .placement: 13, .alignment: 26,
                    ],
                    "MacAlbumHeader": [.size: 17, .placement: 9],
                    "MacAlbumHeaderContainer": [.size: 17, .placement: 9],
                    "MacAlbumPanel": [.placement: 9],
                    "MacHeadArtists": [.size: 28, .placement: 7],
                ]
            ),
        ]
    )
}
