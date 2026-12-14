import BaeKitViews

extension WorkBudgets {
    static let openSearchArtistTurns = TurnException(
        interaction: .openSearchArtist,
        turns: 43,
        reason:
            "the window lays out as the card closes, as the page takes the grid's place and as each of the page's reads and pictures answers"
    )

    static let openSearchArtistExceptions = exceptions(
        of: .openSearchArtist,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "MacActivityButton": [.size: 56],
                    "MacPlayPause": [.size: 60],
                    "MacShuffleButton": [.size: 60],
                    "PlayPauseControl": [.size: 60],
                    "VolumeSliderTrack": [.alignment: 78],
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 8],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 2],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 116, .placement: 58, .alignment: 174,
                    ],
                    "MacMainWindowContainer": [
                        .placement: 58, .alignment: 116,
                    ],
                    "MainWindowChrome": [.placement: 58, .alignment: 116],
                    "MainWindowRoot": [.placement: 58],
                ]
            ),
            (
                "the page's stacks and grid measure their children to work out their own sizes before they place them",
                [
                    "MacMoreMenu": [.alignment: 58],
                    "MacSiteLinks": [.alignment: 62],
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
        ]
    )
}
