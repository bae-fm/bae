import BaeKitViews

extension WorkBudgets {
    static let openFromTrackCreditsTurns = TurnException(
        interaction: .openFromTrackCredits,
        turns: 5,
        reason:
            "the window lays out again at each step as the popover closes and the work's page opens and reads; some runs split the steps over two turns more; a ceiling: the highest of the runs, whose counts differ"
    )

    static let openFromTrackCreditsExceptions = exceptions(
        of: .openFromTrackCredits,
        [
            (
                "these views run their bodies again at each step as the popover closes and the work's page opens and reads",
                [
                    "Artwork": [.body: 6],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacSegmentedControl": [.body: 1],
                    "MacWorkPage": [.body: 3],
                ]
            )
        ]
    )
}
