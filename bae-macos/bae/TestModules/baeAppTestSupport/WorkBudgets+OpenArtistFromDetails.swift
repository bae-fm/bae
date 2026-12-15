import BaeKitViews

extension WorkBudgets {
    static let openArtistFromDetailsTurns = TurnException(
        interaction: .openArtistFromDetails,
        turns: 13,
        reason:
            "the window lays out again at each step as the sheet closes and the artist's page opens and reads; some runs split the steps over two turns more"
    )

    static let openArtistFromDetailsExceptions = exceptions(
        of: .openArtistFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 7],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 5],
                    "ModalHosted": [.body: 9],
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the artist's page opens and reads",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacArtistAlbumTile": [.body: 15],
                    "MacBackButton": [.body: 4],
                    "MacHeadingCount": [.body: 2],
                    "MacLibraryBack": [.body: 4],
                    "MacMoreMenu": [.body: 4],
                    "MacPersonPage": [.body: 4],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                    "MacSegmentedControl": [.body: 2],
                    "MacSiteLinks": [.body: 3],
                ]
            ),
            (
                "each cover shows its placeholder until its picture decodes, and the page shows many covers",
                [
                    "Artwork": [.body: 29]
                ]
            ),
        ]
    )
}
