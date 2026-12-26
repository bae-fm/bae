import BaeKitViews

extension WorkBudgets {
    static let addPersonPictureTurns = TurnException(
        interaction: .personPictures(.addPersonPicture),
        turns: 4,
        reason:
            "the window lays out again at each step as the added picture joins the kept pictures and its tile gets its chip"
    )

    static let addPersonPictureExceptions = exceptions(
        of: .personPictures(.addPersonPicture),
        [
            (
                "the added picture's tile comes with the kept pictures' answer, which the editor's reader takes too, and gets its chip as the call answers",
                [
                    "PictureSection": [.body: 2],
                    "PictureTile": [.body: 3],
                    "SubscriptionReader": [.body: 3],
                ]
            )
        ]
    )
}
