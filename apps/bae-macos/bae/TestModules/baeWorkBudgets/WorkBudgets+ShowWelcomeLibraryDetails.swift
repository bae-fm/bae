import BaeKitViews

extension WorkBudgets {
    static let showWelcomeLibraryDetailsTurns = TurnException(
        interaction: .welcome(.showWelcomeLibraryDetails),
        turns: 4,
        reason:
            "the menu closes, the popover lays out with a spinner, then lays out the sync status once the standing read returns"
    )

    static let showWelcomeLibraryDetailsExceptions = exceptions(
        of: .welcome(.showWelcomeLibraryDetails),
        [
            (
                "the details box and its rows replace their spinner with the library's last known sync status",
                [
                    "MacBox": [.body: 2],
                    "MacBoxRows": [.body: 2],
                    "SettingsTitledBox": [.body: 2],
                    "MacWelcomeLibraryDetails": [.body: 2],
                ]
            )
        ]
    )
}
