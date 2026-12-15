import BaeKitViews

extension WorkBudgets {
    static let newPlaylistWithTrackTurns = TurnException(
        interaction: .newPlaylistWithTrack,
        turns: 8,
        reason:
            "the window lays out again at each step as the menu closes and the new playlist sheet opens; some runs split the steps over two turns more"
    )

    static let newPlaylistWithTrackExceptions = exceptions(
        of: .newPlaylistWithTrack,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 36],
                    "MacCheckbox": [.body: 10],
                    "MacMenuOpener": [.body: 20],
                    "MacSortCriteria": [.body: 10],
                    "MacSortPill": [.body: 10],
                    "ModalHosted": [.body: 12],
                ]
            ),
            (
                "these views run their bodies again at each step as the menu closes and the new playlist sheet opens",
                [
                    "BoxedField": [.body: 11],
                    "MacFormField": [.body: 11],
                    "MacSegmentedControl": [.body: 9],
                    "MacSheet": [.body: 8],
                    "MacSheetFooter": [.body: 8],
                    "NewPlaylistSheet": [.body: 8],
                    "PlaylistFields": [.body: 8],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                ]
            ),
        ]
    )
}
