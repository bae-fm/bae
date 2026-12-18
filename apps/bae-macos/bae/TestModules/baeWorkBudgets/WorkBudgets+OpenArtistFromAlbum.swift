import BaeKitViews

extension WorkBudgets {
    static let openArtistFromAlbumTurns = TurnException(
        interaction: .openArtistFromAlbum,
        turns: 10,
        reason:
            "the window lays out again at each step as the artist's page opens and reads; some runs split the steps over two turns more; repeats count from 9 to 10 turns"
    )

    static let openArtistFromAlbumExceptions = exceptions(
        of: .openArtistFromAlbum,
        [
            (
                "these views run their bodies again at each step as the artist's page opens and reads",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacPersonPage": [.body: 4],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the page shows many covers",
                [
                    // Repeats count from 28 to 29.
                    "Artwork": [.body: 29]
                ]
            ),
        ]
    )
}
