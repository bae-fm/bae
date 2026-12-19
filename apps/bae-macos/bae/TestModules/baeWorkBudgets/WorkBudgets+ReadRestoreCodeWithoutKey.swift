import BaeKitViews

extension WorkBudgets {
    static let readRestoreCodeWithoutKeyExceptions = exceptions(
        of: .readRestoreCodeWithoutKey,
        [
            (
                "The S3 key sheet's fields run again as the sheet takes the keyboard.",
                [
                    "MacS3KeyFields": [.body: 2]
                ]
            )
        ]
    )
}
