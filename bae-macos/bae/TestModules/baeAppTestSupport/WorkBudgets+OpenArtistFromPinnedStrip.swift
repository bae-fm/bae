import BaeKitViews

extension WorkBudgets {
    static let openArtistFromPinnedStripTurns = TurnException(
        interaction: .openArtistFromPinnedStrip,
        turns: 9,
        reason:
            "the window lays out as the page takes the grid's place, and again as each of the page's reads and pictures answers"
    )

    static let openArtistFromPinnedStripExceptions = exceptions(
        of: .openArtistFromPinnedStrip,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 10]
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.size: 13, .placement: 15, .alignment: 30]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 2],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "MacButton": [.alignment: 54],
                    "MacIconButton": [.alignment: 54],
                    "MacMenuOpener": [.alignment: 54],
                ]
            ),
            (
                "the page's stacks and grid measure their children to work out their own sizes before they place them",
                [
                    "MacLibraryPage": [.placement: 12, .alignment: 24],
                    "MacMoreMenu": [.alignment: 72],
                    "MacPersonPage": [.size: 48, .placement: 12],
                    "MacSiteLinks": [.alignment: 75],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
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
        ]
    )
}
