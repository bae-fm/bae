import BaeKitViews

extension WorkBudgets {
    static let showSettingsReceiverDetailsExceptions = exceptions(
        of: .showSettingsReceiverDetails,
        [
            (
                "Presenting the receiver popover changes the key window, so the playback switches and pop-ups update their enabled appearance.",
                [
                    "MacPopUpButton": [.body: 4],
                    "MacSwitch": [.body: 4],
                    "SettingToggleRow": [.body: 2],
                ]
            )
        ]
    )
}
