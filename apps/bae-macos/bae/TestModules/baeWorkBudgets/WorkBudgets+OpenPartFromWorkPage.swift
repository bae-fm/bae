import BaeKitViews

extension WorkBudgets {
    static let openPartFromWorkPageTurns = TurnException(
        interaction: .openPartFromWorkPage,
        turns: 6,
        reason:
            "the window lays out as the part's page takes the work's place and as each of the page's reads and pictures answers"
    )

    static let openPartFromWorkPageExceptions = exceptions(
        of: .openPartFromWorkPage,
        [
            (
                "each cover shows its placeholder until its picture decodes",
                [
                    "Artwork": [.body: 4],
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
                "the back button draws as its title is read",
                [
                    "MacBackButton": [.body: 3],
                    "MacLibraryBack": [.body: 3],
                ]
            ),
        ]
    )
}
