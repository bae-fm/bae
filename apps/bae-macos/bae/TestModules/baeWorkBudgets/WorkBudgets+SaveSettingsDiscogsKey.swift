import BaeKitViews

extension WorkBudgets {
    static let saveSettingsDiscogsKeyTurns = TurnException(
        interaction: .saveSettingsDiscogsKey,
        turns: 6,
        reason:
            "The key section lays out when validation starts, when the stored status becomes valid and when the validation spinner leaves."
    )
    static let saveSettingsDiscogsKeyExceptions = exceptions(
        of: .saveSettingsDiscogsKey,
        [
            (
                "The form redraws the key controls and their section while validation shows a spinner, the saved status arrives and Save becomes available again.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 4],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
