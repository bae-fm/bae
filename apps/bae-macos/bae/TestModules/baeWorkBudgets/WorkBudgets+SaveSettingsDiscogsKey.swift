import BaeKitViews

extension WorkBudgets {
    static let saveSettingsDiscogsKeyTurns = TurnException(
        interaction: .settings(.saveSettingsDiscogsKey),
        turns: 3,
        reason:
            "the form lays out as the validation spinner appears, as the saved status arrives and as the save returns, which ends the spinner"
    )

    static let saveSettingsDiscogsKeyExceptions = exceptions(
        of: .settings(.saveSettingsDiscogsKey),
        [
            (
                "The form redraws the key controls and their section while validation shows a spinner, the saved status arrives and Save becomes available again.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 6],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )
}
