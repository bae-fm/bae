import BaeKitViews

extension WorkBudgets {
    static let confirmDeleteSavedCodeExceptions = exceptions(
        of: .welcome(.confirmDeleteSavedCode),
        [
            (
                "The saved codes column runs as the delete disables the codes and as the listing without the code is read, and the codes' container runs as the question closes and as the delete disables it.",
                [
                    "SavedCodesColumn": [.body: 2],
                    "KeychainRestoreContainer": [.body: 2],
                ]
            )
        ]
    )
}
