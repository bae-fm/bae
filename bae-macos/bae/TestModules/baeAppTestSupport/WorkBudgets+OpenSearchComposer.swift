import BaeKitViews

extension WorkBudgets {
    static let openSearchComposerTurns = TurnException(
        interaction: .openSearchComposer,
        turns: 41,
        reason:
            "the window lays out as the card closes, as the page takes the grid's place and as each of the page's reads and pictures answers"
    )

    static let openSearchComposerExceptions = exceptions(
        of: .openSearchComposer,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 5]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 8],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 4],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                    "PositionRows": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 118, .placement: 59, .alignment: 177,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 59, .alignment: 118,
                    ],
                    "MainWindowChrome": [.placement: 59, .alignment: 118],
                    "MainWindowRoot": [.placement: 59],
                ]
            ),
            (
                "the page's stacks and grid measure their children to work out their own sizes before they place them",
                [
                    "MacMoreMenu": [.alignment: 72],
                    "MacSiteLinks": [.alignment: 85],
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 4],
                    "MacSectionTabs": [.body: 5],
                    "MacTitleBar": [.body: 5],
                ]
            ),
            (
                "the window's content draws again as the card closes and the keyboard leaves the search field",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "VolumeSliderTrack": [.alignment: 78]
                ]
            ),
        ]
    )
}
