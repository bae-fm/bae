import BaeKitViews

extension WorkBudgets {
    static let leaveSettingsSubsonicNameExceptions = exceptions(
        of: .leaveSettingsSubsonicName,
        [
            (
                "Tab moves focus from the username to the password, then the stored username redraws the field.",
                ["CommittedTextField": [.body: 5]]
            )
        ]
    )
}
