import BaeKitViews

extension WorkBudgets {
    /// A new order moves the rows once, and runs no box again.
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
                        "The moved list runs as its rows take their new places. Each list then reads core's settings as they arrive, and the moved one lets go of the order it held as the write returns; neither changes the screen.",
                        ["MacCatalogSources": [.body: 4]]
                    )
                ]
            )
        }

    static let refuseSettingsSourceOrderExceptions = exceptions(
        of: .settings(.refuseSettingsSourceOrder),
        [
            (
                "The rows take their new places, then go back as core refuses the write, and the form runs each of its four boxes for both moves.",
                [
                    "MacBoxRows": [.body: 8],
                    "MacCatalogSources": [.body: 2],
                    "MacGripRow": [.body: 4],
                    "MacSection": [.body: 2],
                    "MacSourceDropRow": [.body: 4],
                    "MacSourceRow": [.body: 4],
                    "MacSourceRows": [.body: 2],
                    "SettingsFormSection": [.body: 8],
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
