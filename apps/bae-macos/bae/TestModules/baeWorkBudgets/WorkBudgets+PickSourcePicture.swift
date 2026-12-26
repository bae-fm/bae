import BaeKitViews

extension WorkBudgets {
    static let pickSourcePictureTurns = TurnException(
        interaction: .personPictures(.pickSourcePicture),
        turns: 5,
        reason:
            "the window lays out again at each step as the tile gets the ring, the viewer reads whether the library keeps the picture and the large picture's bytes answer"
    )

    static let pickSourcePictureExceptions = exceptions(
        of: .personPictures(.pickSourcePicture),
        [
            (
                "the viewer's reader runs its body as it starts and as its flag answers, and the large picture as it spins and as its bytes answer",
                [
                    "RemotePicture": [.body: 2],
                    "SubscriptionReader": [.body: 2],
                ]
            )
        ]
    )
}
