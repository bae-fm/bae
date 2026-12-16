import BaeKitViews

extension WorkBudgets {
    static let changeAlbumSortFieldTurns = TurnException(
        interaction: .changeAlbumSortField,
        turns: 7,
        reason:
            "The window lays out as the chooser opens and closes, as the sort changes and as the replacement list answers."
    )
    static let changeAlbumSortFieldExceptions = exceptions(
        of: .changeAlbumSortField,
        [
            (
                "The library redraws when the sort changes and as the replacement list answers.",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            )
        ]
    )
}
