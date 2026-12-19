import BaeKitViews

extension WorkBudgets {
    static let openArtistFromPinnedStripTurns = TurnException(
        interaction: .openArtistFromPinnedStrip,
        turns: 19,
        reason:
            "The window lays out as the grid gives way to the page, as the page receives its content, and once for each of its 12 covers as the cover decodes."
    )
    static let openArtistFromPinnedStripExceptions = exceptions(
        of: .openArtistFromPinnedStrip,
        [
            (
                "The artwork draws its placeholder and draws again after decoding the cover.",
                [
                    "Artwork": [.body: 30]
                ]
            ),
            (
                "The artist page redraws as its head, sections, and text arrive.",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
        ]
    )
}
