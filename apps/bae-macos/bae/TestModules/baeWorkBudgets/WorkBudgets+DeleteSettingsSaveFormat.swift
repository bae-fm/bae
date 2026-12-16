import BaeKitViews

extension WorkBudgets {
    static let deleteSettingsSaveFormatExceptions = exceptions(
        of: .deleteSettingsSaveFormat,
        [
            (
                "The confirmation returns focus to the pane and the saving read refreshes the format list and the file name preview.",
                [
                    "MacSwitch": [.body: 9],
                    "SettingToggleRow": [.body: 9],
                ]
            )
        ]
    )
}
