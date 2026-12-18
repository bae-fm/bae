import BaeKitViews

extension WorkBudgets {
    static let changeSettingsDownloadLimitExceptions = exceptions(
        of: .changeSettingsDownloadLimit,
        [
            (
                "The pop-ups redraw as the download menu changes focus, and the form supplies new bindings when the preferences read changes.",
                [
                    "MacSwitch": [.body: 2],
                ]
            )
        ]
    )
}
