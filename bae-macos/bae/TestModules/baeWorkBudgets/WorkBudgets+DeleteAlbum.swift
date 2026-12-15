import BaeKitViews

extension WorkBudgets {
    static let deleteAlbumTurns = TurnException(
        interaction: .deleteAlbum,
        turns: 5,
        reason:
            "the window lays out as the question closes, as the delete's write returns and as the grid's reads answer"
    )
    static let deleteAlbumExceptions = exceptions(
        of: .deleteAlbum,
        [
            (
                "the grid draws as the question closes, and again as the album leaves its list",
                [
                    "MacAlbumGrid": [.body: 2]
                ]
            ),
            (
                "the controls draw again as the main window takes the keyboard back from the question, and again as the question's sheet leaves that window",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                ]
            ),
            (
                "the question's sheet leaves the main window, which lays the window out again",
                [
                    "ModalHosted": [.body: 6]
                ]
            ),
        ]
    )
}
