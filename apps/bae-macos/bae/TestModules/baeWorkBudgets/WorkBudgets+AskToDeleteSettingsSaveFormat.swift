import BaeKitViews

extension WorkBudgets {
    static let askToDeleteSettingsSaveFormatExceptions = exceptions(
        of: .askToDeleteSettingsSaveFormat,
        [
            (
                "The format menu closes and the confirmation takes focus from the extras switches.",
                [
                    "MacSwitch": [.body: 9],
                    "SettingToggleRow": [.body: 9],
                ]
            )
        ]
    )
}
