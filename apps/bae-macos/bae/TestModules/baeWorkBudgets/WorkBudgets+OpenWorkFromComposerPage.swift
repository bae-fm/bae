import BaeKitViews

extension WorkBudgets {
    static let openWorkFromComposerPageTurns = TurnException(
        interaction: .openWorkFromComposerPage,
        turns: 7,
        reason:
            "the window lays out as the work's page takes the composer's place and as each of the page's reads and pictures answers; some runs split the steps over a turn more; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openWorkFromComposerPageExceptions = exceptions(
        of: .openWorkFromComposerPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 6],
                ]
            ),
            (
                "the library draws as the page takes its place and as the page's reads answer",
                [
                    "LibraryView": [.body: 3],
                    "MacWorkPage": [.body: 3],
                ]
            ),
            (
                "the back button draws as it appears and again as its title is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            ),
        ]
    )
}
