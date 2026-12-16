import BaeKitViews
/// The exceptions to the default budgets of this interaction: `Interaction.replaceS3Key`.
extension WorkBudgets {
    static let replaceS3KeyTurns = TurnException(
        interaction: .replaceS3Key,
        turns: 9,
        reason:
            "the sheet's presentation and the answers the fake hands on while it opens lay the window out in turns of their own"
    )

    /// Each view type over its default in this interaction.
    static let replaceS3KeyExceptions: [Exception] = exceptions(
        of: .replaceS3Key,
        [
            (
                "the sheet's presentation makes its views as it opens, and the answers the fake hands on while it opens run them and the screen under it again",
                [
                    "IosCloudHome": [.body: 3],
                    "IosList": [.body: 5],
                    "IosS3KeyFields": [.body: 5],
                    "IosScreen": [.body: 3],
                    "IosSection": [.body: 6],
                    "IosSheet": [.body: 6],
                    "IosSyncStatusContainer": [.body: 3],
                    "IosTextField": [.body: 4],
                    "S3KeyReplacementSheet": [.body: 5],
                    "SyncScreen": [.body: 3],
                ]
            )
        ]
    )
}
