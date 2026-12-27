import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFilenameTurns = TurnException(
        interaction: .settings(.typeSettingsFilename),
        turns: 6,
        reason:
            "Focusing the field changes its border, then each saved keystroke lays out the preview."
    )
    static let typeSettingsFilenameExceptions = exceptions(
        of: .settings(.typeSettingsFilename),
        [
            (
                "Focus changes the field border. Each saved keystroke updates the file name field and its preview.",
                [
                    "MacBoxRows": [.body: 6],
                    "MacFileNameField": [.body: 3],
                    "MacFileNameFieldContainer": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
