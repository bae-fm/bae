import BaeKitViews

extension WorkBudgets {
    static let storageSheetFilesExceptions =
        filesTableExceptions(.reverseFileSort)
        + filesTableExceptions(.retryFiles)

    private static func filesTableExceptions(
        _ interaction: StorageActionInteraction
    ) -> [Exception] {
        exceptions(
            of: .storageAction(interaction),
            [
                (
                    "the files' table takes the new sort or drops the failure's notice as the person presses, and then shows the files the read answers",
                    ["ReleaseStorageSheetFiles": [.body: 2]]
                )
            ]
        )
    }
}
