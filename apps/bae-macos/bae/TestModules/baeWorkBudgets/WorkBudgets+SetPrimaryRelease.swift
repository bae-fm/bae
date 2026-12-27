import BaeKitViews

extension WorkBudgets {
    static let setPrimaryReleaseTurns = TurnException(
        interaction: .albumDetail(.setPrimaryRelease),
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let setPrimaryReleaseExceptions = exceptions(
        of: .albumDetail(.setPrimaryRelease),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacButton": [.body: 17],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 11],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "AlbumDetailView": [.body: 3],
                    "Artwork": [.body: 3],
                    "LinkedNamesText": [.body: 2],
                    "MacAlbumActions": [.body: 3],
                    "MacAlbumHeader": [.body: 3],
                    "MacAlbumHeaderContainer": [.body: 3],
                    "MacAlbumPanel": [.body: 3],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacCloseButton": [.body: 3],
                    "MacHeadArtists": [.body: 2],
                    "MacMoreMenu": [.body: 3],
                    "MacReleasePicker": [.body: 3],
                    "MacSegmentedControl": [.body: 3],
                    "MacTrackColumns": [.body: 3],
                ]
            ),
            (
                "the track column runs its body each time the track list hands it rows, as the menu closes and the album's read answers",
                [
                    "VisibleTrackColumn": [.body: 2]
                ]
            ),
        ]
    )
}
