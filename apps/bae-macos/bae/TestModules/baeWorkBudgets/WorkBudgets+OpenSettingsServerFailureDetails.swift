import BaeKitViews

extension WorkBudgets {
    static let openSettingsServerFailureDetailsExceptions = exceptions(
        of: .openSettingsServerFailureDetails,
        [
            (
                "The Details button updates its face as the press begins and ends.",
                [
                    "MacBorderlessButtonStyle.Face": [.body: 2]
                ]
            )
        ]
    )
}
