import BaeKitViews

extension WorkBudgets {
    static let chooseAlbumRatingSystemTurns = TurnException(
        interaction: .chooseAlbumRatingSystem,
        turns: 7,
        reason:
            "the menu's panel lays out as it opens, and the window lays out the form in up to two turns for each of the pick, the write's return and the stored system"
    )

    static let chooseAlbumRatingSystemExceptions = exceptions(
        of: .chooseAlbumRatingSystem,
        [
            (
                "the Ratings rows show the person's pick at once, then show the stored system again as the write returns and the read answers",
                [
                    "MacBoxRows": [.body: 9],
                    "MacPopUpButton": [.body: 7],
                    "MacRow": [.body: 6],
                    "RatingSystemRow": [.body: 6],
                    "SettingsFormSection": [.body: 9],
                ]
            )
        ]
    )
}
