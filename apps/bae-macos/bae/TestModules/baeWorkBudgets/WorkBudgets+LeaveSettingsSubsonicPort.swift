import BaeKitViews

extension WorkBudgets {
    static let leaveSettingsSubsonicPortExceptions = exceptions(
        of: .settings(.leaveSettingsSubsonicPort),
        [
            (
                "Tab moves focus from the port to the username, the port field drops the zeros in front of its number, and runs as the new stored port reaches it.",
                ["CommittedTextField": [.body: 4]]
            )
        ]
    )
}
