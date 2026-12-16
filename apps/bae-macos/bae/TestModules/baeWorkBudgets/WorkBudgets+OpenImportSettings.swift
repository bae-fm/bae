import BaeKitViews

extension WorkBudgets {
    static let openImportSettingsTurns = TurnException(
        interaction: .openImportSettings,
        turns: 5,
        reason:
            "The new pane shows the key field, then lays out as the key opens for editing and the validation spinner appears and leaves."
    )
    static let openImportSettingsExceptions = exceptions(
        of: .openImportSettings,
        [
            (
                "Opening the pane focuses the key field and starts its validation spinner, then the section redraws as the spinner disappears.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 3],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 3],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
