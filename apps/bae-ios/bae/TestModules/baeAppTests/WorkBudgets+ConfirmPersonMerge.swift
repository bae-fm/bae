extension WorkBudgets {
    static let confirmPersonMergeTurns = TurnException(
        interaction: .confirmPersonMerge,
        turns: 4,
        reason:
            "The merge sheet closes and the head answer changes the person and their name on the page."
    )

    static let confirmPersonMergeExceptions = exceptions(
        of: .confirmPersonMerge,
        [
            (
                "The merge sheet closes and the head answer changes the person and their name on the page.",
                [
                    "IosDetailScreen": [.body: 2], "IosMoreMenu": [.body: 2],
                    "IosNavBar": [.body: 2], "IosPersonPage": [.body: 2], "IosScreen": [.body: 2],
                    "PersonPage": [.body: 2], "PersonPageReads": [.body: 2],
                ]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 4]]
            ),
        ]
    )
}
