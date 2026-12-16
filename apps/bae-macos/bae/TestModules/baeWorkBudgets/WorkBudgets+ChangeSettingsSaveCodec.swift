import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveCodecTurns = TurnException(
        interaction: .changeSettingsSaveCodec,
        turns: 4,
        reason:
            "The menu dismisses, the saving read refreshes the format list and the preset read changes the editor’s codec and name."
    )
    static let changeSettingsSaveCodecExceptions = exceptions(
        of: .changeSettingsSaveCodec,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the format list, editor rows and new default name.",
                [
                    "MacBox": [.body: 3],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 5],
                    "MacFieldRow": [.body: 3],
                    "MacPopUpButton": [.body: 12],
                    "MacRow": [.body: 8],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 4],
                    "MacSwitch": [.body: 6],
                    "MacTextField": [.body: 3],
                    "PresetBitDepthRow": [.body: 2],
                    "SavePresetEditor": [.body: 3],
                    "SavePresetSheet": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                ]
            )
        ]
    )
}
