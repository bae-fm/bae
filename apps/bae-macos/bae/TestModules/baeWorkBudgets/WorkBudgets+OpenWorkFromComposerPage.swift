import BaeKitViews

extension WorkBudgets {
    static let openWorkFromComposerPageTurns = TurnException(
        interaction: .personAndWorkPages(.openWorkFromComposerPage),
        turns: 6,
        reason:
            "the window lays out as it replaces the composer's page with the work's page, shows the Back title and the work's rows, and fills both recording covers together"
    )

    static let openWorkFromComposerPageExceptions = exceptions(
        of: .personAndWorkPages(.openWorkFromComposerPage),
        [
            (
                "the library draws as the page takes its place and as the page's reads answer",
                [
                    "LibraryView": [.body: 3],
                    "MacLibraryWork": [.body: 3],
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
