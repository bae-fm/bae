import BaeKitViews

extension WorkBudgets {
    static let changeSettingsSubsonicNetworkExceptions = exceptions(
        of: .changeSettingsSubsonicNetwork,
        [
            (
                "The menu changes focus and the preferences read redraws the form with the new network selection.",
                [
                    "CommittedTextField": [.body: 9],
                    "MacPopUpButton": [.body: 4],
                    "MacSwitch": [.body: 3],
                    "SettingToggleRow": [.body: 3],
                ]
            )
        ]
    )
}
