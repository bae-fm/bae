extension WorkBudgets {
    static let previewPersonMergeExceptions = exceptions(
        of: .previewPersonMerge,
        [
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 2]]
            )
        ]
    )
}
