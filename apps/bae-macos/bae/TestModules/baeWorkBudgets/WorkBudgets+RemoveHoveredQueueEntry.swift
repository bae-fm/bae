import BaeKitViews

extension WorkBudgets {
    static let removeHoveredQueueEntryTurns = TurnException(
        interaction: .removeHoveredQueueEntry,
        turns: 10,
        reason:
            "The row shows Remove under the pointer, the button shows its press, and the table animates the removal before the queue's reads arrive."
    )

    static let removeHoveredQueueEntryExceptions = exceptions(
        of: .removeHoveredQueueEntry,
        [
            (
                "The queue redraws the hovered row and the rows around it when the entry leaves.",
                [
                    // Repeats count 6 or 7.
                    "Artwork": [.body: 7],
                    // Repeats count from 4 to 7.
                    "MacQueueRow": [.body: 7],
                    // Repeats count 2 or 3.
                    "MacTrackRow": [.body: 3],
                ]
            ),
            (
                "The Remove button draws its pressed and released appearances.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            ),
            (
                "The queue status and the entry list arrive separately.",
                [
                    "QueueTabContainer": [.body: 2],
                    "QueueTabContent": [.body: 2],
                ]
            ),
        ]
    )
}
