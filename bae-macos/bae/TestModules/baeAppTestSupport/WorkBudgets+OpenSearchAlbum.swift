import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumTurns = TurnException(
        interaction: .openSearchAlbum,
        turns: 26,
        reason:
            "the window lays out as the card closes, as the grid scrolls to the album and as the album's detail opens"
    )

    static let openSearchAlbumExceptions = exceptions(
        of: .openSearchAlbum,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 180, .alignment: 136,
                    ],
                    "MacActivityButton": [.size: 28, .alignment: 24],
                    "MacAvatarButton": [.alignment: 24],
                    "MacIconButton": [.size: 152, .alignment: 112],
                    "MacPlayPause": [.size: 30, .alignment: 15],
                    "MacSearchField": [.alignment: 24],
                    "MacSectionTabs": [.alignment: 24],
                    "MacShuffleButton": [.size: 30, .alignment: 15],
                    "MacVolumeSlider": [.alignment: 24],
                    "PlayPauseControl": [.size: 30, .alignment: 15],
                    "VolumeSliderTrack": [.alignment: 38],
                ]
            ),
            (
                "SwiftUI's vertical stacks place their children and ask for alignment guides while they work out their own sizes, and do so again as they place the children in the window",
                [
                    "LibraryView": [.placement: 10, .alignment: 20],
                    "MacAlbumGrid": [.placement: 10, .alignment: 20],
                ]
            ),
            (
                "the grid draws as the picked album opens, as it scrolls the card into view, and as its page is ready",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 82, .placement: 41, .alignment: 123,
                    ],
                    "MacMainWindowContainer": [
                        .size: 41, .placement: 41, .alignment: 82,
                    ],
                    "MainWindowChrome": [
                        .size: 41, .placement: 41, .alignment: 82,
                    ],
                    "MainWindowRoot": [.size: 41, .placement: 41],
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 3],
                    "MacSectionTabs": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
