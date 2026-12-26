import BaeKitViews

extension WorkBudgets {
    static let pickKeptPictureTurns = TurnException(
        interaction: .personPictures(.pickKeptPicture),
        turns: 4,
        reason:
            "the window lays out again at each step as the tile gets the ring, the viewer reads the picked picture and shows it with its actions"
    )

    static let pickKeptPictureExceptions = exceptions(
        of: .personPictures(.pickKeptPicture),
        [
            (
                "the sheet's reader runs its body as the ring moves to the picked tile, and the viewer's reader as it starts and as its picture answers",
                ["SubscriptionReader": [.body: 3]]
            )
        ]
    )
}
