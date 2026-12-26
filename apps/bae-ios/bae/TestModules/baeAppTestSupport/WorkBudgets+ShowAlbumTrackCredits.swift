extension WorkBudgets {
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
