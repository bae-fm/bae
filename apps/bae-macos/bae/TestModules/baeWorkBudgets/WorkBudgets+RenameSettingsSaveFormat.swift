import BaeKitViews

extension WorkBudgets {
    static let renameSettingsSaveFormatTurns = TurnException(
        interaction: .renameSettingsSaveFormat,
        turns: 4,
        reason:
            "The field changes as the person edits it and releases focus, then the two saving reads update the list and the editor."
    )
    static let renameSettingsSaveFormatExceptions = exceptions(
        of: .renameSettingsSaveFormat,
        [
            (
                "The editor redraws for the draft and field focus, and the two saving reads redraw the list and editor with the stored name.",
                [
                    "BoxedField": [.body: 2],
                    "MacBox": [.body: 4],
                    "MacBoxRows": [.body: 7],
                    "MacButton": [.body: 6],
                    "MacFieldRow": [.body: 4],
                    "MacPopUpButton": [.body: 6],
                    "MacRow": [.body: 9],
                    "MacSheet": [.body: 4],
                    "MacSheetFooter": [.body: 5],
                    "MacTextField": [.body: 4],
                    "PresetBitDepthRow": [.body: 2],
                    "SavePresetEditor": [.body: 4],
                    "SavePresetSheet": [.body: 2],
                ]
            )
        ]
    )
}
