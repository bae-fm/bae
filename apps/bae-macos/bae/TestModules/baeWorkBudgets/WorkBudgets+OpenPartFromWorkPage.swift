import BaeKitViews

extension WorkBudgets {
    static let openPartFromWorkPageTurns = TurnException(
        interaction: .personAndWorkPages(.openPartFromWorkPage),
        turns: 5,
        reason:
            "the window lays out as the part's page takes the work's place and as each of the page's reads answers"
    )

    static let openPartFromWorkPageExceptions = exceptions(
        of: .personAndWorkPages(.openPartFromWorkPage),
        [
            (
                "the library draws as the page takes its place and as the page's reads answer",
                [
                    "LibraryView": [.body: 3],
                    "MacLibraryWork": [.body: 3],
                ]
            ),
            (
                "the back button draws as its title is read",
                [
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                ]
            ),
        ]
    )
}
