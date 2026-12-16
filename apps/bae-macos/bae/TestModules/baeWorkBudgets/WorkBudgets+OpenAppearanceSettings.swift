import BaeKitViews

extension WorkBudgets {
    static let openAppearanceSettingsExceptions = exceptions(
        of: .openAppearanceSettings,
        [
            (
                "The accent and Detail controls redraw after their swatches and sketches report the positions of their radio buttons.",
                [
                    "MacAccentPicker": [.body: 2],
                    "MacPictureChoice": [.body: 2],
                ]
            )
        ]
    )
}
