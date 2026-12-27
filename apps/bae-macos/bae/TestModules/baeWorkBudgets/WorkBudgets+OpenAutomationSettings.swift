import BaeKitViews

extension WorkBudgets {
    static let openAutomationSettingsExceptions = exceptions(
        of: .settings(.openAutomationSettings),
        [
            (
                "The Status row and the notice under it run as the pane opens and again with the status its read answers, and the form's sections place their rows again.",
                [
                    "MacBoxRows": [.body: 6],
                    "MacRow": [.body: 4],
                    "McpStatusNotice": [.body: 2],
                    "McpStatusRow": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
