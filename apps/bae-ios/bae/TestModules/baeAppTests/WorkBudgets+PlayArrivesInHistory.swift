import BaeKitViews

extension WorkBudgets {
    /// Each view type over its default as a play arrives in a scrolled
    /// History, by why.
    static let playArrivesAboveInHistoryExceptions: [Exception] = exceptions(
        of: .history(.playArrivesAbove),
        playArrivesInHistoryNumbers
    )

    /// Each view type over its default as a play arrives at History's top, by
    /// why.
    static let playArrivesAtTopOfHistoryExceptions: [Exception] = exceptions(
        of: .history(.playArrivesAtTop),
        playArrivesInHistoryNumbers
    )

    /// Each view type over its default as Back from a play's album brings in
    /// the play that arrived meanwhile, by why.
    static let backFromPlayedAlbumExceptions: [Exception] = exceptions(
        of: .history(.backFromPlayedAlbum),
        playArrivesInHistoryNumbers
    )

    private static let playArrivesInHistoryNumbers = [
        (
            "the count and the rows are read apart: the count adds a place to the list, and the rows give each place its play",
            [
                "HistoryPlays": [ViewWork.body: 2]
            ]
        )
    ]
}
