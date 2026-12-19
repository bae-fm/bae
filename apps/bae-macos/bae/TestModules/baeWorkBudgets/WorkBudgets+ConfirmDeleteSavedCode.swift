import BaeKitViews

extension WorkBudgets {
    static let confirmDeleteSavedCodeExceptions = exceptions(
        of: .confirmDeleteSavedCode,
        [
            (
                "The saved codes section runs again as the question closes and as the listing without the code is read.",
                [
                    "KeychainRestoreContainer": [.body: 3],
                    "KeychainRestoreSection": [.body: 2],
                ]
            )
        ]
    )
}
