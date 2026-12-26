import BaeKitViews

extension WorkBudgets {
    static let removePersonPictureTurns = TurnException(
        interaction: .personPictures(.removePersonPicture),
        turns: 3,
        reason:
            "the window lays out again as Remove clears the pick and as the kept pictures answer without the removed one"
    )

    static let removePersonPictureExceptions = exceptions(
        of: .personPictures(.removePersonPicture),
        [
            (
                "Remove clears the pick at once and the kept pictures answer afterwards, so the section and the sheet's reader run their bodies for each",
                [
                    "PictureSection": [.body: 2],
                    "SubscriptionReader": [.body: 3],
                ]
            )
        ]
    )
}
