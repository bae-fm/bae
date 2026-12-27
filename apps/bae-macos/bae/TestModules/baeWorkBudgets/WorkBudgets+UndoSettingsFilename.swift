import BaeKitViews

extension WorkBudgets {
    static let undoSettingsFilenameExceptions = exceptions(
        of: .settings(.undoSettingsFilename),
        [
            (
                "Delete and Undo each write the pattern, and each write updates the file name field and its preview.",
                [
                    "MacBoxRows": [.body: 6],
                    "MacFileNameField": [.body: 2],
                    "MacFileNameFieldContainer": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
