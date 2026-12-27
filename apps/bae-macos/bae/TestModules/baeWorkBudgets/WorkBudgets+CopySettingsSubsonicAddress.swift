import BaeKitViews

extension WorkBudgets {
    static let copySettingsSubsonicAddressExceptions = exceptions(
        of: .settings(.copySettingsSubsonicAddress),
        [
            (
                "The Copy button updates its face as the press begins and ends.",
                [
                    "IconHoverButtonStyle.Hovering": [.body: 2]
                ]
            )
        ]
    )
}
