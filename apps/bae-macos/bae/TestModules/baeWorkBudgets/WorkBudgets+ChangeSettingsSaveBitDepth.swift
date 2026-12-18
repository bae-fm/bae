import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitDepthExceptions = exceptions(
        of: .changeSettingsSaveBitDepth,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bit depth.",
                [
                    "MacPopUpButton": [.body: 6]
                ]
            )
        ]
    )
}
