import BaeKitViews

extension WorkBudgets {
    static let openSearchArtistTurns = TurnException(
        interaction: .openSearchArtist,
        turns: 8,
        reason:
            "the window lays out as the card closes, as the page takes the grid's place and as each of the page's reads and pictures answers"
    )
    static let openSearchArtistExceptions = exceptions(
        of: .openSearchArtist,
        [
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6]
                ]
            ),
            (
                "the page draws as it opens, again as each of its reads answers, and again as it takes the window's width for its columns",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 8],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 2],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSiteLinks": [.body: 2],
                ]
            ),
            (
                "picking a result empties the search field, closes the card and gives up the keyboard, and the title bar draws for each",
                [
                    "MacSearchField": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
