import BaeKitViews

extension WorkBudgets {
    static let openArtistFromGridHeadingTurns = TurnException(
        interaction: .openArtistFromGridHeading,
        turns: 18,
        reason:
            "The window lays out as the grid gives way to the page and as the page receives its content and covers."
    )
    static let openArtistFromGridHeadingExceptions = exceptions(
        of: .openArtistFromGridHeading,
        [
            (
                "The artwork draws its placeholder and draws again after decoding the cover.",
                [
                    "Artwork": [.body: 29]
                ]
            ),
            (
                "The artist page redraws as its head, sections, and text arrive.",
                [
                    "MacPersonPage": [.body: 5],
                ]
            ),
        ]
    )
}
