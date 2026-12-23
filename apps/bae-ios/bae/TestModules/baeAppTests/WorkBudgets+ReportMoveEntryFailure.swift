extension WorkBudgets {
    static let reportMoveEntryFailureExceptions = exceptions(
        of: .reportMoveEntryFailure,
        [
            (
                "The list draws the move while the write waits, then the failed write puts the row back.",
                ["PlaylistEntries": [.body: 2]]
            )
        ]
    )
}
