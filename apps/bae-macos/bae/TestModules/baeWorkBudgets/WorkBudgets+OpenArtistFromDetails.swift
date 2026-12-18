import BaeKitViews

extension WorkBudgets {
    static let openArtistFromDetailsTurns = TurnException(
        interaction: .openArtistFromDetails,
        turns: 11,
        reason:
            "the window lays out again at each step as the sheet closes and the artist's page opens and reads; some runs split the steps over two turns more; repeats count from 8 to 11 turns"
    )

    static let openArtistFromDetailsExceptions = exceptions(
        of: .openArtistFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the artist's page opens and reads",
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
