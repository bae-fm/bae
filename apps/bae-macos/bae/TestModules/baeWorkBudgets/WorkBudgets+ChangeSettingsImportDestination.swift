import BaeKitViews

extension WorkBudgets {
    static let changeSettingsImportDestinationExceptions = exceptions(
        of: .importSettings(.changeDestination),
        [
            (
                "The pop-up redraws as its menu opens and closes, and the import form redraws its controls when the configuration read supplies the new destination.",
                [
                    "MacImportDestination": [.body: 3],
                    "MacPopUpButton": [.body: 4],
                    "MacSwitch": [.body: 11],
                    "SettingToggleRow": [.body: 11],
                ]
            )
        ]
    )
}
