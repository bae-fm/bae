import BaeKitViews

extension WorkBudgets {
    static let groupAlbumsByArtistTurns = TurnException(
        interaction: .groupAlbumsByArtist,
        turns: 6,
        reason:
            "the window lays out as the choice changes, and again as the new list's count, groups and first page answer"
    )
    static let groupAlbumsByArtistExceptions = exceptions(
        of: .groupAlbumsByArtist,
        [
            (
                "the library draws as the person's choice changes, and again as the new list's count, groups and first page answer",
                [
                    "LibraryView": [.body: 3],
                    "MacAlbumGrid": [.body: 4],
                ]
            )
        ]
    )
}
