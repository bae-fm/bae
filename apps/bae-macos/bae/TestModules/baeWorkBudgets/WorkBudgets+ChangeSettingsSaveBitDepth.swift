import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitDepthExceptions = exceptions(
        of: .changeSettingsSaveBitDepth,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bit depth.",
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
                    "PresetBitDepthRow": [.body: 1],
                    "SavePresetEditor": [.body: 1],
                    "SavePresetSheet": [.body: 1],
                ]
            )
        ]
    )
}
