import BaeKitViews

extension WorkBudgets {
    static let rejectSettingsDiscogsKeyTurns = TurnException(
        interaction: .rejectSettingsDiscogsKey,
        turns: 4,
        reason:
            "The validation spinner appears and leaves as the key section adds the rejection notice."
    )
    static let rejectSettingsDiscogsKeyExceptions = exceptions(
        of: .rejectSettingsDiscogsKey,
        [
            (
                "The key section redraws its field and notices while the test submits the key and the refusal replaces the spinner.",
                [
                    "DiscogsKeySection": [.body: 2],
                    "DiscogsSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 4],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "SecondaryButtonStyle.Face": [.body: 4],
                    "SettingsFormSection": [.body: 4],
                ]
            )
        ]
    )
}
