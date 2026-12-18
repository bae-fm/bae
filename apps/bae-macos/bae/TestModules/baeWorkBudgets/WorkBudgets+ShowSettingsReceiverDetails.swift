import BaeKitViews

extension WorkBudgets {
    static let showSettingsReceiverDetailsExceptions = exceptions(
        of: .showSettingsReceiverDetails,
        [
            (
                "Presenting the receiver popover changes the key window, so the playback switches and pop-ups update their enabled appearance.",
                [
                    "MacSwitch": [.body: 2],
                    "SettingToggleRow": [.body: 1],
                ]
            )
        ]
    )
}
