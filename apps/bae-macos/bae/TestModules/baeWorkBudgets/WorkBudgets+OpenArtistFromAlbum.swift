import BaeKitViews

extension WorkBudgets {
    static let openArtistFromAlbumTurns = TurnException(
        interaction: .openArtistFromAlbum,
        turns: 9,
        reason:
            "the window lays out again at each step as the artist's page opens and reads; some runs split the steps over two turns more; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openArtistFromAlbumExceptions = exceptions(
        of: .openArtistFromAlbum,
        [
            (
                "these views run their bodies again at each step as the artist's page opens and reads",
                [
                    "MacBackButton": [.body: 2],
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 1],
                    "MacLibraryBack": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacPersonPage": [.body: 4],
                    "MacSegmentedControl": [.body: 1],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the page shows many covers",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 28]
                ]
            ),
        ]
    )
}
