import BaeKitViews

extension WorkBudgets {
    static let leaveSettingsSubsonicNameExceptions = exceptions(
        of: .settings(.leaveSettingsSubsonicName),
        [
            (
                "Tab moves focus from the username to the password, which runs both fields, then the username field runs as the stored username reaches it.",
                ["CommittedTextField": [.body: 3]]
            )
        ]
    )
}
