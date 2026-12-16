import BaeKitViews

extension WorkBudgets {
    static let closeSettingsSaveFormatExceptions = exceptions(
        of: .closeSettingsSaveFormat,
        [
            (
                "Done changes the button’s pressed state and closes the sheet, which returns focus to the form’s controls.",
                [
                    "MacSwitch": [.body: 6],
                    "PrimaryButtonStyle.Face": [.body: 2],
                    "SettingToggleRow": [.body: 6],
                ]
            )
        ]
    )
}
