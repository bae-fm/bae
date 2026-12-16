extension WorkBudgets {
    static let showAlbumReleaseDetailsTurns = TurnException(
        interaction: .showAlbumReleaseDetails,
        turns: 6,
        reason:
            "The scroll lays out the rows entering the viewport and starts the release details read."
    )
}
