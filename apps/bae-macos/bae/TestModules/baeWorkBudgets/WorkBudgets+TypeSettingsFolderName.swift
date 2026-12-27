import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFolderNameTurns = TurnException(
        interaction: .settings(.typeSettingsFolderName),
        turns: 6,
        reason:
            "Focusing the field changes its border, then each saved keystroke lays out the preview."
    )
    static let typeSettingsFolderNameExceptions = exceptions(
        of: .settings(.typeSettingsFolderName),
        [
            (
                "Focus changes the field border. Each saved keystroke updates the folder name field and its preview.",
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
