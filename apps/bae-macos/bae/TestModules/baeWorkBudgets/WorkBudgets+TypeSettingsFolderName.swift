import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFolderNameTurns = TurnException(
        interaction: .typeSettingsFolderName,
        turns: 6,
        reason:
            "Focusing the field changes its border, then each saved keystroke lays out the preview."
    )
    static let typeSettingsFolderNameExceptions = exceptions(
        of: .typeSettingsFolderName,
        [
            (
                "Each saved keystroke sends a new saving snapshot, and the pane rebuilds its sections and the name preview.",
                [
                    "FormatsSettingsTab": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 2],
                    "MacFileNameField": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacRow": [.body: 6],
                    "MacSection": [.body: 6],
                    "MacSwitch": [.body: 6],
                    "PresetRow": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                    "SettingsFormSection": [.body: 6],
                    "SettingsPane": [.body: 2],
                ]
            )
        ]
    )
}
