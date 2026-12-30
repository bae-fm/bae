import BaeKitViews

extension WorkBudgets {
    static let pickSettingsServerExceptions = exceptions(
        of: .settings(.pickSettingsServer),
        [
            (
                "The Discogs box draws the pick at once, and the form redraws as the stored server arrives.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacCatalogServerSection": [.body: 3],
                    "SettingsFormSection": [.body: 8],
                ]
            ),
            (
                "The key's row comes into the box, then its field takes the keyboard.",
                [
                    "DiscogsKeySection": [.body: 2],
                    "DiscogsSettingsContent": [.body: 2],
                    "KeyField": [.body: 2],
                    "MacButton": [.body: 2],
                    "MacFieldRow": [.body: 2],
                ]
            ),
        ]
    )
}
