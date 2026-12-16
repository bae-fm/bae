import BaeKitViews

extension WorkBudgets {
    static let openPartFromComposerPageTurns = TurnException(
        interaction: .openPartFromComposerPage,
        turns: 7,
        reason:
            "the window lays out as the work's page takes the composer's place and as each of the page's reads and pictures answers"
    )

    static let openPartFromComposerPageExceptions = exceptions(
        of: .openPartFromComposerPage,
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
