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
                    "MacBox": [.body: 3],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 4],
                    "MacFieldRow": [.body: 3],
                    "MacPopUpButton": [.body: 6],
                    "MacRow": [.body: 4],
                    "MacSheet": [.body: 3],
                    "MacSheetFooter": [.body: 3],
                    "MacTextField": [.body: 3],
                    "PresetBitDepthRow": [.body: 1],
                    "SavePresetEditor": [.body: 3],
                    "SavePresetSheet": [.body: 1],
                ]
            )
        ]
    )
}
