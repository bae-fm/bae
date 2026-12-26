import BaeKitViews

extension WorkBudgets {
    static let pickAnotherSourcePictureExceptions = exceptions(
        of: .personPictures(.pickAnotherSourcePicture),
        [
            (
                "the viewer's reader runs its body as it starts the new pick's read, and as the flag answers and it shows the new pick",
                ["SubscriptionReader": [.body: 2]]
            )
        ]
    )
}
