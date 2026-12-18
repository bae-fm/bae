import BaeKitViews

extension WorkBudgets {
    static let openArtistFromDetailsTurns = TurnException(
        interaction: .openArtistFromDetails,
        turns: 10,
        reason:
            "the window lays out again at each step as the sheet closes and the artist's page opens and reads; some runs split the steps over two turns more; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openArtistFromDetailsExceptions = exceptions(
        of: .openArtistFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 4],
                    "MacIconButton": [.body: 1],
                    "MacMenuOpener": [.body: 2],
                    "ModalHosted": [.body: 8],
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the artist's page opens and reads",
                [
                    "MacArtistAlbumTile": [.body: 12],
                    "MacBackButton": [.body: 2],
                    "MacHeadingCount": [.body: 1],
                    "MacLibraryBack": [.body: 2],
                    // a ceiling: the highest of the runs, whose counts differ
                    "MacPersonPage": [.body: 4],
                    "MacSegmentedControl": [.body: 1],
                    "MacSiteLinks": [.body: 1],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the page shows many covers",
                [
                    // a ceiling: the highest of the runs, whose counts differ
                    "Artwork": [.body: 29]
                ]
            ),
            (
                "these views run their bodies again at each step as the page's answers arrive one at a time; a ceiling: the highest of the runs, whose counts differ",
                [
                    "StableOptionalText": [.body: 12]
                ]
            ),
        ]
    )
}
