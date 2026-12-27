import BaeKitViews

extension WorkBudgets {
    static let openAppearanceSettingsExceptions = exceptions(
        of: .settings(.openAppearanceSettings),
        [
            (
                "The Detail control redraws after its sketches report the positions of its radio buttons.",
                [
                    "MacPictureChoice": [.body: 2]
                ]
            )
        ]
    )
}
