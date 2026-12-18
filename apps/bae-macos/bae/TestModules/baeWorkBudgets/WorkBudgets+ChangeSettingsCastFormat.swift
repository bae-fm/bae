import BaeKitViews

extension WorkBudgets {
    static let changeSettingsCastFormatExceptions = exceptions(
        of: .changeSettingsCastFormat,
        [
            (
                "The conversion pop-up redraws during its menu and the playback rows redraw their bindings when the saved format arrives.",
                [
                    "MacSwitch": [.body: 2],
                    "SettingToggleRow": [.body: 1],
                ]
            )
        ]
    )
}
