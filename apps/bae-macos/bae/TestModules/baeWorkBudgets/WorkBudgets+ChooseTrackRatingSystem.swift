import BaeKitViews

extension WorkBudgets {
    static let chooseTrackRatingSystemExceptions = exceptions(
        of: .libraryPane(.chooseTrackRatingSystem),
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
