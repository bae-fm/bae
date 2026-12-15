import BaeKitViews

extension WorkBudgets {
    static let setPrimaryReleaseTurns = TurnException(
        interaction: .setPrimaryRelease,
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let setPrimaryReleaseExceptions = exceptions(
        of: .setPrimaryRelease,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 14],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 10],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "AlbumDetailView": [.body: 2],
                    "Artwork": [.body: 2],
                    "LinkedNamesText": [.body: 2],
                    "MacAlbumActions": [.body: 2],
                    "MacAlbumHeader": [.body: 2],
                    "MacAlbumHeaderContainer": [.body: 2],
                    "MacAlbumPanel": [.body: 2],
                    "MacCloseButton": [.body: 2],
                    "MacHeadArtists": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacReleasePicker": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacTrackColumns": [.body: 2],
                ]
            ),
        ]
    )
}
