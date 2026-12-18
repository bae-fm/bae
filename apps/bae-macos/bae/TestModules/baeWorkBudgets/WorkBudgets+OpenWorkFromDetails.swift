import BaeKitViews

extension WorkBudgets {
    static let openWorkFromDetailsTurns = TurnException(
        interaction: .openWorkFromDetails,
        turns: 4,
        reason:
            "the window lays out again at each step as the sheet closes and the work's page opens and reads; some runs split the steps over two turns more"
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
                    "Artwork": [.body: 5],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacSegmentedControl": [.body: 1],
                    "MacWorkPage": [.body: 3],
                ]
            ),
        ]
    )
}
