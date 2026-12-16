import BaeKitViews

extension WorkBudgets {
    static let changeSettingsToneExceptions = exceptions(
        of: .changeSettingsTone,
        [
            (
                "The Tone pop-up redraws as the menu opens and updates its chosen title after selection.",
                [
                    "MacPopUpButton": [.body: 3]
                ]
            )
        ]
    )
}
