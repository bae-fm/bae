import BaeKitViews

extension WorkBudgets {
    static let cancelNewPlaylistTurns = TurnException(
        interaction: .cancelNewPlaylist,
        turns: 5,
        reason:
            "the window lays out again at each step as the New playlist sheet closes; some runs split the steps over two turns more"
    )

    static let cancelNewPlaylistExceptions = exceptions(
        of: .cancelNewPlaylist,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 12],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                    "ModalHosted": [.body: 6],
                ]
            ),
            (
                "the sheet's views run their bodies again as the New playlist sheet closes",
                [
                    "BoxedField": [.body: 2],
                    "MacFormField": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "NewPlaylistSheet": [.body: 2],
                    "PlaylistFields": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 2],
                ]
            ),
        ]
    )
}
