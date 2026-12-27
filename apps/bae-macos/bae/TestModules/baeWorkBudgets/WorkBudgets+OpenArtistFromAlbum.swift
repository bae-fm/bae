import BaeKitViews

extension WorkBudgets {
    static let openArtistFromAlbumTurns = TurnException(
        interaction: .personAndWorkPages(.openArtistFromAlbum),
        turns: 10,
        reason:
            "the window lays out again at each step as the artist's page opens and reads; some runs split the steps over two turns more; repeats count from 8 to 10 turns"
    )

    static let openArtistFromAlbumExceptions = exceptions(
        of: .personAndWorkPages(.openArtistFromAlbum),
        [
            (
                "these views, and the page's own pictures, run their bodies again at each step as the artist's page opens and reads",
                [
                    "Artwork": [.body: 15],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacPersonPage": [.body: 5],
                ]
            )
        ]
    )
}
