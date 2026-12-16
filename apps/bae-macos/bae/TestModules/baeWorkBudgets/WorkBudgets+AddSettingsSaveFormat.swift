import BaeKitViews

extension WorkBudgets {
    static let addSettingsSaveFormatTurns = TurnException(
        interaction: .addSettingsSaveFormat,
        turns: 7,
        reason:
            "The list adds a row, the sheet takes focus, and the preset read loads the editor and its name field."
    )
    static let addSettingsSaveFormatExceptions = exceptions(
        of: .addSettingsSaveFormat,
        [
            (
                "The saving read adds the row, opening the sheet changes the form controls’ focus, and the preset read and the initial name populate the editor.",
                [
                    "BoxedField": [.body: 2],
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 5],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 6],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 3],
                    "MacSwitch": [.body: 9],
                    "MacTextField": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 3],
                    "SecondaryButtonStyle.Face": [.body: 3],
                    "SettingToggleRow": [.body: 9],
                ]
            )
        ]
    )
}
