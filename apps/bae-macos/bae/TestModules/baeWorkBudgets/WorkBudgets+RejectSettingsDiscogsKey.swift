import BaeKitViews

extension WorkBudgets {
    static let rejectSettingsDiscogsKeyExceptions = exceptions(
        of: .settings(.rejectSettingsDiscogsKey),
        [
            (
                "The key section redraws its field and notices while the test submits the key and the refusal replaces the spinner.",
                [
                    "DiscogsKeySection": [.body: 2],
                    "DiscogsSettingsContent": [.body: 2],
                    "MacBoxRows": [.body: 4],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                    "SettingsFormSection": [.body: 4],
                ]
            )
        ]
    )
}
