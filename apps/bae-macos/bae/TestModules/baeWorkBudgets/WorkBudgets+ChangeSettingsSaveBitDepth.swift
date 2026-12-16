import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitDepthTurns = TurnException(
        interaction: .changeSettingsSaveBitDepth,
        turns: 4,
        reason:
            "The menu dismisses, then the saving read refreshes the list and the preset read updates the sheet."
    )
    static let changeSettingsSaveBitDepthExceptions = exceptions(
        of: .changeSettingsSaveBitDepth,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bit depth.",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 4],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 11],
                    "MacRow": [.body: 7],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 3],
                    "MacSwitch": [.body: 6],
                    "MacTextField": [.body: 2],
                    "PresetBitDepthRow": [.body: 2],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                ]
            )
        ]
    )
}
