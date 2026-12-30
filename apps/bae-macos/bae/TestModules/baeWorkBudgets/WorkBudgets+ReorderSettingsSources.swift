import BaeKitViews

extension WorkBudgets {
    /// A new order redraws its list three times: as the rows take their new
    /// places, as core's settings arrive and as the write returns. The form
    /// runs its boxes' and sections' bodies again with it.
    static let reorderSettingsSourcesExceptions =
        [
            SettingsInteraction.dragSettingsSource,
            .pressSettingsSourceArrowKey,
            .moveSettingsSourceByAction,
        ]
        .flatMap { interaction in
            exceptions(
                of: .settings(interaction),
                [
                    (
                        "The rows take their new places, core's settings arrive and the write returns.",
                        [
                            "MacBoxRows": [.body: 9],
                            "MacCatalogSources": [.body: 3],
                            "MacGripRow": [.body: 6],
                            "MacSection": [.body: 3],
                            "MacSourceDropRow": [.body: 6],
                            "SettingsFormSection": [.body: 9],
                        ]
                    )
                ]
            )
        }

    static let refuseSettingsSourceOrderExceptions = exceptions(
        of: .settings(.refuseSettingsSourceOrder),
        [
            (
                "The rows take their new places, then go back as core refuses the write.",
                [
                    "MacBoxRows": [.body: 6],
                    "MacCatalogSources": [.body: 2],
                    "MacGripRow": [.body: 4],
                    "MacSection": [.body: 2],
                    "MacSourceDropRow": [.body: 4],
                    "SettingsFormSection": [.body: 6],
                ]
            )
        ]
    )

    static let turnOnSettingsSourceExceptions = exceptions(
        of: .settings(.turnOnSettingsSource),
        [
            (
                "The key's field shows and takes the keyboard, then the section redraws as the read of the stored key starts and returns.",
                [
                    "DiscogsKeySection": [.body: 3],
                    "DiscogsSettingsContent": [.body: 3],
                    "KeyField": [.body: 2],
                    "MacButton": [.body: 3],
                    "MacFieldRow": [.body: 3],
                ]
            )
        ]
    )
}
