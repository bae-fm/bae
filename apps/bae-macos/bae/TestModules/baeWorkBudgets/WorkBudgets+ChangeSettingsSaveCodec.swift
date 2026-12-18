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
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 5],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 2],
                    "MacPopUpButton": [.body: 7],
                    "MacRow": [.body: 3],
                    "MacSheet": [.body: 2],
                    "MacSheetFooter": [.body: 2],
                    "MacTextField": [.body: 2],
                    "PresetBitDepthRow": [.body: 1],
                    "SavePresetEditor": [.body: 2],
                    "SavePresetSheet": [.body: 1],
                ]
            )
        ]
    )
}
