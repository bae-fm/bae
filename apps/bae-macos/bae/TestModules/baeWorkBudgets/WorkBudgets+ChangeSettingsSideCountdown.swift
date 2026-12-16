import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSideCountdownExceptions = exceptions(
        of: .changeSettingsSideCountdown,
        [
            (
                "The countdown pop-up redraws during its menu and the playback form redraws the binding rows when the saved countdown arrives.",
                [
                    "MacPopUpButton": [.body: 4],
                    "MacSwitch": [.body: 6],
                    "SettingToggleRow": [.body: 3],
                ]
            )
        ]
    )
}
