import BaeKitViews

extension WorkBudgets {
    static let pickArtistInListTurns = TurnException(
        interaction: .pickArtistInList,
        turns: 21,
        reason:
            "the window lays out again at each step as the row is picked, as the page's head, bio, sections and first tiles each answer, and as the page takes the column's width for its tiles"
    )

    static let pickArtistInListExceptions = exceptions(
        of: .pickArtistInList,
        [
            (
                "a person's page draws as it opens and again as each of its reads answers, and as it takes the column's width for its tiles",
                [
                    "MacArtistAlbumGrid": [.body: 2],
                    "MacPersonPage": [.body: 5],
                    "MacPersonSection": [.body: 2],
                    "MacPersonSectionRows": [.body: 2],
                    "MacSectionHeader": [.body: 2],
                ]
            ),
            (
                "the page's heading and site links run their bodies again as the page's answers arrive one at a time; a ceiling: the highest of the runs, whose counts differ",
                [
                    "MacHeadingCount": [.body: 2],
                    "MacSiteLinks": [.body: 2],
                ]
            ),
            (
                "each cover or picture shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 29]
                ]
            ),
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 2],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                ]
            ),
        ]
    )
}
