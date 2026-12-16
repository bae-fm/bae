extension WorkBudgets {
    static let previewPersonMergeExceptions = exceptions(
        of: .previewPersonMerge,
        [
            (
                "The preview replaces the finder and its keyboard, then measures the merge details once they arrive.",
                ["IosSheet": [.body: 4]]
            ),
            (
                "The read container builds while it waits and runs again when its answer changes the content.",
                ["LiveReadContainer": [.body: 2]]
            ),
        ]
    )
}
