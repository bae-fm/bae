import BaeKitViews

extension WorkBudgets {
    /// A new order moves the rows once. The list and the form's boxes run
    /// again as core's settings arrive with the order already drawn.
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
                        "The rows take their new places. Then core's settings arrive, which the pane reads, so the form runs its boxes again, and the write returns, which the list runs for to let go of the order it held.",
                        [
                            "MacBoxRows": [.body: 6],
                            "MacCatalogSources": [.body: 3],
                            "SettingsFormSection": [.body: 6],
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
                    "MacSourceRow": [.body: 4],
                    "MacSourceRows": [.body: 2],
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
