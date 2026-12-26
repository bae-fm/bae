extension WorkBudgets {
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
