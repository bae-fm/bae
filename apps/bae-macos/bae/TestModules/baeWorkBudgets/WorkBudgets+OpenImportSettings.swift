import BaeKitViews

extension WorkBudgets {
    static let openImportSettingsExceptions = exceptions(
        of: .settings(.openImportSettings),
        [
            (
                "Opening the pane focuses the key field, whose box draws its ring, and starts its validation spinner, then the section redraws as the spinner disappears.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 3],
                    "KeyField": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 3],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
