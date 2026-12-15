import BaeKitViews

extension WorkBudgets {
    static let openArtistFromAlbumTurns = TurnException(
        interaction: .openArtistFromAlbum,
        turns: 14,
        reason:
            "the window lays out again at each step as the artist's page opens and reads; some runs split the steps over two turns more; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openArtistFromAlbumExceptions = exceptions(
        of: .openArtistFromAlbum,
        [
            (
                "these views run their bodies again at each step as the artist's page opens and reads",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacBackButton": [.body: 4],
                    "MacButton": [.body: 7],
                    "MacIconButton": [.body: 2],
                    "MacLibraryBack": [.body: 4],
                    "MacMenuOpener": [.body: 5],
                    "MacMoreMenu": [.body: 3],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the page shows many covers",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 30]
                ]
            ),
        ]
    )
}
