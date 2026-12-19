import BaeKitViews

extension WorkBudgets {
    static let openWorkFromDetailsTurns = TurnException(
        interaction: .openWorkFromDetails,
        turns: 6,
        reason:
            "the window lays out again at each step as the sheet closes and the work's page opens and reads; some runs split the steps over two turns more; repeats count from 4 to 6 turns"
    )

    static let openWorkFromDetailsExceptions = exceptions(
        of: .openWorkFromDetails,
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "ModalHosted": [.body: 8]
                ]
            ),
            (
                "these views run their bodies again at each step as the sheet closes and the work's page opens and reads",
                [
                    // Repeats count 5 or 6.
                    "Artwork": [.body: 6],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacWorkPage": [.body: 3],
                ]
            ),
        ]
    )
}
