import BaeKitViews

extension WorkBudgets {
    static let retryFailedArtistsTurns = TurnException(
        interaction: .personAndWorkPages(.retryFailedArtists),
        turns: 3,
        reason:
            "the window lays out as the list takes the failure's place, again as the list's count answers and again as its rows answer"
    )

    static let retryFailedArtistsExceptions = exceptions(
        of: .personAndWorkPages(.retryFailedArtists),
        [
            (
                "the list's rows draw as the list takes the failure's place, again as its count answers and again as its rows answer",
                ["KeptListRows": [.body: 3]]
            )
        ]
    )
}
