import BaeKitViews

extension WorkBudgets {
    static let openSearchArtistTurns = TurnException(
        interaction: .openSearchArtist,
        turns: 8,
        reason:
            "the window lays out as the card closes, the page replaces the grid and the person's reads answer"
    )
    static let openSearchArtistExceptions = exceptions(
        of: .openSearchArtist,
        [
            (
                "the page draws as its header, links and albums arrive and as it arranges the albums in columns",
                [
                    "Artwork": [.body: 5],
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacIconButton": [.body: 6],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 4],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSiteLinks": [.body: 4],
                ]
            ),
            (
                "picking a result empties the field, closes the card and gives up the keyboard, and the title bar draws as they change",
                [
                    "MacSearchField": [.body: 4],
                    "MacTitleBar": [.body: 5],
                ]
            ),
        ]
    )
}
