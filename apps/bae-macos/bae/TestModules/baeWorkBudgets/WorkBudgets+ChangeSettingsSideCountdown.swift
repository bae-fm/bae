import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSideCountdownExceptions = exceptions(
        of: .changeSettingsSideCountdown,
        [
            (
                "The countdown pop-up redraws during its menu and the playback form redraws the binding rows when the saved countdown arrives.",
                [
                    "MacSwitch": [.body: 2],
                    "SettingToggleRow": [.body: 1],
                ]
            )
        ]
    )
}
