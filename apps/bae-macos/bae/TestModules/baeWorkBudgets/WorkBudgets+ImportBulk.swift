import BaeKitViews

extension WorkBudgets {
    static let pressImportBulkRowExceptions = exceptions(
        of: .importBulk(.pressRow),
        [
            (
                "The pressed row draws pressed and then released.",
                ["MacBulkActionRowButtonStyle.Row": [.body: 2]]
            )
        ]
    )
}
