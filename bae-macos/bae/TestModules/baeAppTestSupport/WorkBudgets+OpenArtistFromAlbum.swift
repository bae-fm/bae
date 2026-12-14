import BaeKitViews

extension WorkBudgets {
    static let openArtistFromAlbumTurns = TurnException(
        interaction: .openArtistFromAlbum,
        turns: 12,
        reason:
            "the window lays out again at each step as the artist's page opens and reads; some runs split the steps over two turns more"
    )

    static let openArtistFromAlbumExceptions = exceptions(
        of: .openArtistFromAlbum,
        [
            (
                "these views run their bodies again at each step as the artist's page opens and reads",
                [
                    "Artwork": [.body: 7],
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacBackButton": [.body: 4],
                    "MacButton": [.body: 7],
                    "MacIconButton": [.body: 2],
                    "MacLibraryBack": [.body: 4],
                    "MacMenuOpener": [.body: 5],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window roots and ask for their alignment guides, in each turn in which the window lays out as the artist's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "MacMainWindow": [
                        .size: 54, .placement: 27, .alignment: 81,
                    ],
                    "MacMainWindowContainer": [
                        .size: 27, .placement: 27, .alignment: 54,
                    ],
                    "MainWindowChrome": [
                        .size: 27, .placement: 27, .alignment: 54,
                    ],
                    "MainWindowRoot": [.size: 27, .placement: 27],
                ]
            ),
            (
                "SwiftUI's stacks ask these views their sizes, places and alignment guides several times while they work out their own, in each turn in which the window lays out as the artist's page opens and reads; some runs lay out in a few passes more than others, and the numbers allow three",
                [
                    "LibraryView": [.placement: 18, .alignment: 36],
                    "MacIconButton": [.alignment: 61],
                    "MacLibraryPage": [.placement: 14, .alignment: 27],
                    "MacMenuOpener": [.alignment: 61],
                    "MacMoreMenu": [.alignment: 81],
                    "MacPersonPage": [.size: 54, .placement: 14],
                    "MacSiteLinks": [.alignment: 85],
                ]
            ),
        ]
    )
}
