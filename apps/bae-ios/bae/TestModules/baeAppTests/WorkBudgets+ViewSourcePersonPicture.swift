extension WorkBudgets {
    static let viewSourcePersonPictureTurns = TurnException(
        interaction: .viewSourcePersonPicture,
        turns: 3,
        reason: "The full-screen cover opens before the kept-status and picture bytes arrive."
    )

    static let viewSourcePersonPictureExceptions = exceptions(
        of: .viewSourcePersonPicture,
        [
            (
                "The source picture shows a spinner as its bytes load and replaces the spinner when the image decodes.",
                ["IosRemotePicture": [.body: 3]]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 2]]
            ),
        ]
    )
}
