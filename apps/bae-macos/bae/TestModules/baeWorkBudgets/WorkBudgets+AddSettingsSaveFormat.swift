import BaeKitViews

extension WorkBudgets {
    static let addSettingsSaveFormatTurns = TurnException(
        interaction: .addSettingsSaveFormat,
        turns: 5,
        reason:
            "The list adds a row, the sheet takes focus, and the preset read loads the editor and its name field."
    )
    static let addSettingsSaveFormatExceptions = exceptions(
        of: .addSettingsSaveFormat,
        [
            (
                "The saving read adds the row, opening the sheet changes the form controls’ focus, and the preset read and the initial name populate the editor.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 4],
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
