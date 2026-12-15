import BaeKitViews

extension WorkBudgets {
    static let openArtistFromGridHeadingTurns = TurnException(
        interaction: .openArtistFromGridHeading,
        turns: 13,
        reason:
            "the window lays out as the page takes the grid's place, and again as each of the page's reads and pictures answers"
    )
    static let openArtistFromGridHeadingExceptions = exceptions(
        of: .openArtistFromGridHeading,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 30]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacArtistAlbumTile": [.body: 13],
                    "MacButton": [.body: 4],
                    "MacHeadingCount": [.body: 2],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                    "StableOptionalText": [.body: 13],
                ]
            ),
        ]
    )
}
