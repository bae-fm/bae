import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicNetworkExceptions = exceptions(
        of: .changeSettingsSubsonicNetwork,
        [
            (
                "The menu changes focus and the preferences read redraws the form with the new network selection.",
                [
                    "CommittedTextField": [.body: 3],
                    "MacSwitch": [.body: 1],
                    "SettingToggleRow": [.body: 1],
                ]
            )
        ]
    )
}
