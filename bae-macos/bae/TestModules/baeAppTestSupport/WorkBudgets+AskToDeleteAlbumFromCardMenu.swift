import BaeKitViews

extension WorkBudgets {
    static let askToDeleteAlbumFromCardMenuExceptions = exceptions(
        of: .askToDeleteAlbumFromCardMenu,
        [
            (
                "the controls draw again as the question's window takes the keyboard from the main window, and again as its sheet attaches to that window",
                [
                    "MacButton": [.body: 8],
                    "MacCheckbox": [.body: 4],
                    "MacMenuOpener": [.body: 8],
                    "MacSortCriteria": [.body: 4],
                    "MacSortPill": [.body: 4],
                ]
            ),
            (
                "the question's sheet attaches to the main window, which lays the window out again",
                [
                    "ModalHosted": [.body: 6]
                ]
            ),
            (
                "the window places its root views again as the question's sheet attaches to it",
                [
                    "MacMainWindow": [.placement: 5],
                    "MacMainWindowContainer": [.placement: 5],
                    "MainWindowChrome": [.placement: 5],
                    "MainWindowRoot": [.placement: 5],
                ]
            ),
        ]
    )
}
