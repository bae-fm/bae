import BaeKitViews

extension WorkBudgets {
    static let pickAlbumCardRangeExceptions = exceptions(
        of: .pickAlbumCardRange,
        [
            (
                "each pass that lays the window out measures the title bar and the now playing bar again, and their stacks ask each control for its size and alignment guides",
                [
                    "IconHoverButtonStyle.Hovering": [.size: 6, .alignment: 5],
                    "MacActivityButton": [.size: 6, .alignment: 5],
                    "MacAvatarButton": [.alignment: 5],
                    "MacButton": [.alignment: 5],
                    "MacMenuOpener": [.alignment: 5],
                    "MacSearchField": [.alignment: 5],
                    "MacSectionTabs": [.alignment: 5],
                ]
            ),
            (
                "SwiftUI's hosting transactions and AppKit's display cycle each measure and place the window's root views and ask for their alignment guides",
                [
                    "MacMainWindow": [.size: 6, .placement: 3, .alignment: 9],
                    "MacMainWindowContainer": [
                        .size: 3, .placement: 3, .alignment: 6,
                    ],
                    "MainWindowChrome": [
                        .size: 3, .placement: 3, .alignment: 6,
                    ],
                    "MainWindowRoot": [.size: 3, .placement: 3],
                ]
            ),
        ]
    )
}
