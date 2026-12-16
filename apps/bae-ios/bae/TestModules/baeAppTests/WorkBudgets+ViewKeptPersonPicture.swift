extension WorkBudgets {
    static let viewKeptPersonPictureTurns = TurnException(
        interaction: .viewKeptPersonPicture,
        turns: 3,
        reason: "The full-screen cover opens before the kept-picture read answers."
    )

    static let viewKeptPersonPictureExceptions = exceptions(
        of: .viewKeptPersonPicture,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 2]]
            )
        ]
    )
}
