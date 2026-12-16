import BaeKitViews

extension WorkBudgets {
    static let openSettingsSaveFormatTurns = TurnException(
        interaction: .openSettingsSaveFormat,
        turns: 3,
        reason:
            "The window presents the sheet and lays out the editor and its name after the preset read answers."
    )
    static let openSettingsSaveFormatExceptions = exceptions(
        of: .openSettingsSaveFormat,
        [
            (
                "Opening the sheet changes the parent controls’ focus and the editor redraws when the preset read supplies the initial name.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacRow": [.body: 3],
                    "MacSwitch": [.body: 6],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                ]
            )
        ]
    )
}
