import BaeKitViews

extension WorkBudgets {
    static let pickAnotherSourcePictureExceptions = exceptions(
        of: .pickAnotherSourcePicture,
        [
            (
                "the viewer's reader and its Keep run their bodies as the pick changes, while the last pick stays, and as the new pick's flag answers",
                [
                    "MacButton": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            )
        ]
    )
}
