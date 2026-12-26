import BaeKitViews

extension WorkBudgets {
    static let leaveSettingsSubsonicNameExceptions = exceptions(
        of: .leaveSettingsSubsonicName,
        [
            (
                "Tab moves focus from the username to the password, which runs both fields, then the stored username redraws the pane's three fields.",
                ["CommittedTextField": [.body: 5]]
            )
        ]
    )
}
