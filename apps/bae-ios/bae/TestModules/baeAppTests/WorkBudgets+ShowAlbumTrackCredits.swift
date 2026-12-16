extension WorkBudgets {
    static let showAlbumTrackCreditsTurns = TurnException(
        interaction: .showAlbumTrackCredits,
        turns: 4,
        reason:
            "The track menu closes, the credits sheet appears, and its read replaces the loading view."
    )

    static let showAlbumTrackCreditsExceptions = exceptions(
        of: .showAlbumTrackCredits,
        [
            (
                "The credits read replaces the spinner with the track’s credited musicians.",
                ["DetailReadContainer": [.body: 2]]
            )
        ]
    )
}
