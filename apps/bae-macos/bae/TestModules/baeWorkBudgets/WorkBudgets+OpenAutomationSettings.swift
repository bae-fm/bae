import BaeKitViews

extension WorkBudgets {
    static let openAutomationSettingsExceptions = exceptions(
        of: .openAutomationSettings,
        [
            (
                "The Status row turns Refresh off while the status read runs and on again with the status it read, and the form's sections place their rows again each time.",
                [
                    "MacBoxRows": [.body: 6],
                    "MacRow": [.body: 4],
                    "McpStatusRow": [.body: 3],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
