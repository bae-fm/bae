import BaeKitViews

extension WorkBudgets {
    static let playOnReceiverWhileItsOwnerDecidesTurns = TurnException(
        interaction: .settings(.playOnReceiverWhileItsOwnerDecides),
        turns: 3,
        reason:
            "the row lays out as it says Connecting…, as it says that the receiver's owner decides and as it says Playing"
    )

    static let playOnReceiverWhileItsOwnerDecidesExceptions = exceptions(
        of: .settings(.playOnReceiverWhileItsOwnerDecides),
        [
            (
                "the row and its spinner draw again for Connecting…, for Accept on the receiver and for Playing",
                [
                    "CastWaitSpinner": [.body: 3],
                    "FoundReceiverLine": [.body: 3],
                ]
            )
        ]
    )
}
