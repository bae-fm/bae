import BaeKitViews

extension WorkBudgets {
    static let checkSettingsDiscogsKeyTurns = TurnException(
        interaction: .settings(.checkSettingsDiscogsKey),
        turns: 3,
        reason:
            "the form lays out as the validation spinner appears, as the saved status arrives and as the check returns, which ends the spinner"
    )

    static let checkSettingsDiscogsKeyExceptions = exceptions(
        of: .settings(.checkSettingsDiscogsKey),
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
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
