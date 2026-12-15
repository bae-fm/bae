import BaeKitViews

extension WorkBudgets {
    static let openArtistFromPinnedStripTurns = TurnException(
        interaction: .openArtistFromPinnedStrip,
        turns: 12,
        reason:
            "the window lays out as the page takes the grid's place, and again as each of the page's reads and pictures answers"
    )
    static let openArtistFromPinnedStripExceptions = exceptions(
        of: .openArtistFromPinnedStrip,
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
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacMoreMenu": [.body: 2],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                ]
            ),
        ]
    )
}
