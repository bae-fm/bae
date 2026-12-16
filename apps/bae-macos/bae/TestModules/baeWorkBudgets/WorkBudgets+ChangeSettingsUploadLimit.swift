import BaeKitViews

extension WorkBudgets {
    static let changeSettingsUploadLimitExceptions = exceptions(
        of: .changeSettingsUploadLimit,
        [
            (
                "The pop-ups redraw as the upload menu changes focus, and the form supplies new bindings when the preferences read changes.",
                [
                    "MacPopUpButton": [.body: 6],
                    "MacSwitch": [.body: 6],
                ]
            )
        ]
    )
}
