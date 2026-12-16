import BaeKitViews

extension WorkBudgets {
    static let openAlbumFromHistoryMenuTurns = TurnException(
        interaction: .openAlbumFromHistoryMenu,
        turns: 7,
        reason:
            "The library lays out after selection and as the page receives its data and cover"
    )

    static let openAlbumFromHistoryMenuExceptions = exceptions(
        of: .openAlbumFromHistoryMenu,
        [
            (
                "the cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 2]
                ]
            ),
            (
                "the grid runs its body again at each step as the page's answers arrive one at a time",
                [
                    "MacAlbumGrid": [.body: 4]
                ]
            ),
        ]
    )
}
