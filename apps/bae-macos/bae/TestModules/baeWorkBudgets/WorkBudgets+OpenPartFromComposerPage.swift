import BaeKitViews

extension WorkBudgets {
    static let openPartFromComposerPageTurns = TurnException(
        interaction: .openPartFromComposerPage,
        turns: 9,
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
                    "LibraryView": [.body: 7],
                    "MacWorkPage": [.body: 7],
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
