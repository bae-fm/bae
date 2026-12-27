import BaeKitViews

extension WorkBudgets {
    static let openArtistFromPinnedStripTurns = TurnException(
        interaction: .personAndWorkPages(.openArtistFromPinnedStrip),
        turns: 7,
        reason:
            "The window lays out as the grid gives way to the page and as the page receives its content."
    )
    static let openArtistFromPinnedStripExceptions = exceptions(
        of: .personAndWorkPages(.openArtistFromPinnedStrip),
        [
            (
                "The artist page and its own pictures redraw as its head, sections, and text arrive.",
                [
                    "Artwork": [.body: 16],
                    "MacPersonPage": [.body: 5],
                ]
            ),
            rowsTakeTheirIds,
        ]
    )
}
