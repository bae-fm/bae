import BaeKitViews

extension WorkBudgets {
    static let toggleSettingsDiscogsExceptions = exceptions(
        of: .settings(.toggleSettingsDiscogs),
        [
            (
                "Turning Discogs off turns the key field off and takes the keyboard from it: its box dims, then loses its ring.",
                [
                    "KeyField": [.body: 2]
                ]
            )
        ]
    )
}
