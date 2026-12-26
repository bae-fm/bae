import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSaveBitDepthExceptions = exceptions(
        of: .saveFormat(.changeBitDepth),
        [
            (
                "The menu changes focus and the saving and preset reads redraw the list and the editor with the new bit depth.",
                [
                    "MacPopUpButton": [.body: 6]
                ]
            ),
            (
                "The pop-up that was chosen from draws the choice at once, and again as its write returns.",
                ["PresetPopUpButton": [.body: 4]]
            ),
        ]
    )
}
