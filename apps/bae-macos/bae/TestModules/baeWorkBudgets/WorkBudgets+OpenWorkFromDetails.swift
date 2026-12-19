import BaeKitViews

extension WorkBudgets {
    static let openWorkFromDetailsTurns = TurnException(
        interaction: .openWorkFromDetails,
        turns: 8,
        reason:
            "the window lays out as the sheet closes, then for the work page's head, its other reads, the Back button's title and the covers, which the fake core answers in frames of their own; repeats count from 6 to 8 turns, as the sheet's close lands in one turn or two"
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
                    // Repeats count 7 or 8.
                    "Artwork": [.body: 8],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacWorkPage": [.body: 3],
                ]
            ),
        ]
    )
}
