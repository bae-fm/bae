import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitrateExceptions = exceptions(
        of: .changeSettingsSaveBitrate,
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bitrate.",
                [
                    "MacPopUpButton": [.body: 6]
                ]
            )
        ]
    )
}
