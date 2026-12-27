import BaeKitViews

extension WorkBudgets {
    static let openPartFromComposerPageTurns = TurnException(
        interaction: .personAndWorkPages(.openPartFromComposerPage),
        turns: 6,
        reason:
            "the window lays out as the work's page takes the composer's place and as each of the page's reads and pictures answers"
    )

    static let openPartFromComposerPageExceptions = exceptions(
        of: .personAndWorkPages(.openPartFromComposerPage),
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
