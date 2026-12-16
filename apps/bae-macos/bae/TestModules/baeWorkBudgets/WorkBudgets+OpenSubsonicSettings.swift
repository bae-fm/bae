import BaeKitViews

extension WorkBudgets {
    static let openSubsonicSettingsExceptions = exceptions(
        of: .openSubsonicSettings,
        [
            (
                "The port field redraws after its native text field publishes its initial focus.",
                [
                    "CommittedTextField": [.body: 4]
                ]
            )
        ]
    )
}
