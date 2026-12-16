import BaeKitViews

extension WorkBudgets {
    static let openArtistFromGridHeadingTurns = TurnException(
        interaction: .openArtistFromGridHeading,
        turns: 20,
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
                "The page redraws as its reads answer and the controls redraw as focus changes when the page replaces the grid.",
                [
                    "MacButton": [.body: 3],
                    "MacIconButton": [.body: 3],
                    "MacMenuOpener": [.body: 3],
                    "MacMoreMenu": [.body: 4],
                    "MacPersonPage": [.body: 5],
                    "MacSiteLinks": [.body: 4],
                ]
            ),
        ]
    )
}
