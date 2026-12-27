import BaeKitViews

extension WorkBudgets {
    static let heartTrackTurns = TurnException(
        interaction: .albumDetail(.heartTrack),
        turns: 10,
        reason:
            "the window lays out again at each step as the menu closes, the write returns and the album's read answers; some runs split the steps over two turns more"
    )

    static let heartTrackExceptions = exceptions(
        of: .albumDetail(.heartTrack),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 11],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 9],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes, the write returns and the album's read answers",
                [
                    "MacTrackRow": [.body: 3],
                    "TrackRowView": [.body: 3],
                ]
            ),
        ]
    )
}
