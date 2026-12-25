import BaeKitViews

extension WorkBudgets {
    static let leaveSettingsSubsonicPortExceptions = exceptions(
        of: .leaveSettingsSubsonicPort,
        [
            (
                "Tab moves focus from the port to the username, the port field drops the zeros in front of its number, and a new stored port redraws the pane's three fields.",
                ["CommittedTextField": [.body: 6]]
            )
        ]
    )
}
