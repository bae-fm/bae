import BaeKitViews

extension WorkBudgets {
    static let deleteReleaseTurns = TurnException(
        interaction: .deleteRelease,
        turns: 16,
        reason:
            "the window lays out again at each step as the alert opens and closes, the release is deleted and the reads answer; some runs split the steps over two turns more"
    )

    static let deleteReleaseExceptions = exceptions(
        of: .deleteRelease,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 22],
                    "MacCheckbox": [.body: 11],
                    "MacMenuOpener": [.body: 22],
                    "MacSortCriteria": [.body: 11],
                    "MacSortPill": [.body: 11],
                    "ModalHosted": [.body: 15],
                ]
            ),
            (
                "these views run their bodies again at each step as the alert opens and closes, the release is deleted and the reads answer",
                [
                    "MacAlbumGrid": [.body: 3]
                ]
            ),
            (
                "the open page draws the album's remaining release as its reads answer, which they do before the delete returns and closes the page",
                [
                    "AlbumDetailView": [.body: 4],
                    "MacAlbumActions": [.body: 4],
                    "MacAlbumHeader": [.body: 4],
                    "MacAlbumHeaderContainer": [.body: 4],
                    "MacAlbumPanel": [.body: 4],
                    "MacMoreMenu": [.body: 4],
                    "MacTrackColumns": [.body: 4],
                    "VisibleTrackColumn": [.body: 4],
                ]
            ),
        ]
    )
}
