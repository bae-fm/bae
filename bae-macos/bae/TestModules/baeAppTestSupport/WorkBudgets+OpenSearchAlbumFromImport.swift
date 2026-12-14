import BaeKitViews

extension WorkBudgets {
    static let openSearchAlbumFromImportTurns = TurnException(
        interaction: .openSearchAlbumFromImport,
        turns: 22,
        reason:
            "the window lays out as the card closes, as the grid scrolls to the album and as the album's detail opens"
    )

    static let openSearchAlbumFromImportExceptions = exceptions(
        of: .openSearchAlbumFromImport,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4]
                ]
            ),
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [
                        .size: 592, .alignment: 464,
                    ],
                    "MacActivityButton": [.size: 284, .alignment: 237],
                    "MacAvatarButton": [.alignment: 237],
                    "MacIconButton": [.size: 308],
                    "MacMenuOpener": [.alignment: 249],
                    "MacPlayPause": [.size: 60],
                    "MacSearchField": [.alignment: 237],
                    "MacSectionTabs": [
                        .size: 96, .placement: 45, .alignment: 237,
                    ],
                    "MacShuffleButton": [.size: 60],
                    "MacTitleBar": [.size: 48, .placement: 46, .alignment: 93],
                    "MacVolumeSlider": [.alignment: 50],
                    "PlayPauseControl": [.size: 60],
                    "VolumeSliderTrack": [.alignment: 78],
                ]
            ),
            (
                "the section switch builds the library again, which opens and scrolls to the picked album while the title bar and the bar's controls draw for each change",
                [
                    "MacAlbumGrid": [.body: 2],
                    "MacButton": [.body: 10],
                    "MacCheckbox": [.body: 3],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 3],
                    "MacSortPill": [.body: 3],
                    "ModalHosted": [.body: 15],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [
                        .size: 106, .placement: 53, .alignment: 159,
                    ],
                    "MacMainWindowContainer": [
                        .size: 53, .placement: 53, .alignment: 106,
                    ],
                    "MainWindowChrome": [
                        .size: 53, .placement: 53, .alignment: 106,
                    ],
                    "MainWindowRoot": [.size: 53, .placement: 53],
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
        ]
    )
}
