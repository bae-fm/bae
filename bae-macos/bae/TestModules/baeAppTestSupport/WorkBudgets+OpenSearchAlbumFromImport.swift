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
