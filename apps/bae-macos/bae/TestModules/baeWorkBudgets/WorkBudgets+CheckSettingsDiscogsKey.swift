import BaeKitViews

extension WorkBudgets {
    static let checkSettingsDiscogsKeyTurns = TurnException(
        interaction: .checkSettingsDiscogsKey,
        turns: 6,
        reason:
            "The form shows the validation spinner, then replaces its warning when the saved key’s status changes."
    )
    static let checkSettingsDiscogsKeyExceptions = exceptions(
        of: .checkSettingsDiscogsKey,
        [
            (
                "The validation spinner appears and the saved status redraws the form before the spinner leaves.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 2],
                    "MacItem": [.body: 2],
                    "MacNotice": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 4],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
