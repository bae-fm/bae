import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.replaceS3Key`.
extension WorkBudgets {
    /// Each view type over its default in this interaction.
    static let replaceS3KeyExceptions: [Exception] = exceptions(
        of: .replaceS3Key,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosCloudHome": [.body: 2],
                    "IosList": [.body: 4],
                    "IosS3KeyFields": [.body: 4],
                    "IosScreen": [.body: 2],
                    "IosSection": [.body: 5],
                    "IosSheet": [.body: 5],
                    "IosSyncStatusContainer": [.body: 2],
                    "S3KeyReplacementSheet": [.body: 4],
                    "IosSettingsSync": [.body: 2],
                ]
            )
        ]
    )
}
