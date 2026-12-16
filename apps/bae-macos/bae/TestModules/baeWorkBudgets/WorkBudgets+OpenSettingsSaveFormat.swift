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
                    "BoxedField": [.body: 2],
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 3],
                    "MacRow": [.body: 3],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacSwitch": [.body: 6],
                    "MacTextField": [.body: 2],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                ]
            )
        ]
    )
}
