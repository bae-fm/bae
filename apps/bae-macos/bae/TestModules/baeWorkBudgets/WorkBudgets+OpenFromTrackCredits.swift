import BaeKitViews

extension WorkBudgets {
    static let openFromTrackCreditsTurns = TurnException(
        interaction: .albumDetail(.openFromTrackCredits),
        turns: 7,
        reason:
            "the window lays out as the popover closes, then for the work page's head, its other reads, the Back button's title and the covers, which the fake core answers in frames of their own; repeats count 6 or 7 turns, as the popover's close lands in the click's turn or the next"
    )

    static let openFromTrackCreditsExceptions = exceptions(
        of: .albumDetail(.openFromTrackCredits),
        [
            (
                "these views run their bodies again at each step as the popover closes and the work's page opens and reads",
                [
                    "Artwork": [.body: 4],
                    "LibraryView": [.body: 3],
                    "MacBackButton": [.body: 2],
                    "MacLibraryBack": [.body: 2],
                    "MacLibraryWork": [.body: 3],
                ]
            ),
            (
                "the person's page runs its body again at each step as the popover closes and the page opens and reads",
                [
                    "MacPersonPage": [.body: 5]
                ]
            ),
        ]
    )
}
