import BaeKitViews

extension WorkBudgets {
    static let openArtistFromGridHeadingTurns = TurnException(
        interaction: .openArtistFromGridHeading,
        turns: 7,
        reason:
            "the window lays out as the page takes the grid's place, and again as each of the page's reads and pictures answers"
    )

    static let openArtistFromGridHeadingExceptions = exceptions(
        of: .openArtistFromGridHeading,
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
                    "LibraryView": [.placement: 14, .alignment: 28]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 4],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "MacButton": [.alignment: 52],
                    "MacIconButton": [.alignment: 52],
                    "MacMenuOpener": [.alignment: 52],
                ]
            ),
            (
                "the page's stacks and grid measure their children to work out their own sizes before they place them",
                [
                    "MacLibraryPage": [.placement: 11, .alignment: 22],
                    "MacMoreMenu": [.alignment: 78],
                    "MacPersonPage": [.size: 44, .placement: 11],
                    "MacSiteLinks": [.size: 17, .alignment: 93],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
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
        ]
    )
}
