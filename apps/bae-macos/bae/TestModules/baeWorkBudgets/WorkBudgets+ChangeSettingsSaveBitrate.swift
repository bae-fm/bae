import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitrateExceptions = exceptions(
        of: .changeSettingsSaveBitrate,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bitrate.",
                [
                    "MacBox": [.body: 1],
                    "MacBoxRows": [.body: 4],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 1],
                    "MacPopUpButton": [.body: 6],
                    "MacRow": [.body: 2],
                    "MacSheet": [.body: 1],
                    "MacSheetFooter": [.body: 1],
                    "MacTextField": [.body: 1],
                    "PresetBitrateRow": [.body: 1],
                    "SavePresetEditor": [.body: 1],
                    "SavePresetSheet": [.body: 1],
                ]
            )
        ]
    )
}
