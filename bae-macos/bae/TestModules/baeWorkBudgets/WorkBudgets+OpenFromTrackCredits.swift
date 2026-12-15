import BaeKitViews

extension WorkBudgets {
    static let openFromTrackCreditsTurns = TurnException(
        interaction: .openFromTrackCredits,
        turns: 6,
        reason:
            "the window lays out again at each step as the popover closes and the work's page opens and reads; some runs split the steps over two turns more"
    )

    static let openFromTrackCreditsExceptions = exceptions(
        of: .openFromTrackCredits,
        [
            (
                "these views run their bodies again at each step as the popover closes and the work's page opens and reads",
                [
                    "Artwork": [.body: 6],
                    "LibraryView": [.body: 4],
                    "MacBackButton": [.body: 4],
                    "MacLibraryBack": [.body: 4],
                    "MacSegmentedControl": [.body: 2],
                    "MacWorkPage": [.body: 4],
                ]
            )
        ]
    )
}
