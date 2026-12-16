import BaeKitViews

extension WorkBudgets {
    static let typeSettingsFilenameTurns = TurnException(
        interaction: .typeSettingsFilename,
        turns: 6,
        reason:
            "Focusing the field changes its border, then each saved keystroke lays out the preview."
    )
    static let typeSettingsFilenameExceptions = exceptions(
        of: .typeSettingsFilename,
        [
            (
                "Each saved keystroke sends a new saving snapshot, and the pane rebuilds its sections and the name preview. The add button also redraws for focus.",
                [
                    "FormatsSettingsTab": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 3],
                    "MacFileNameField": [.body: 4],
                    "MacIconButton": [.body: 2],
                    "MacMenuOpener": [.body: 2],
                    "MacMoreMenu": [.body: 2],
                    "MacRow": [.body: 6],
                    "MacSection": [.body: 5],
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
