import BaeKitViews

extension WorkBudgets {
    static let deleteReleaseTurns = TurnException(
        interaction: .albumDetail(.deleteRelease),
        turns: 16,
        reason:
            "the window lays out again at each step as the alert opens and closes, the release is deleted and the reads answer; some runs split the steps over two turns more"
    )

    static let deleteReleaseExceptions = exceptions(
        of: .albumDetail(.deleteRelease),
        [
            (
                "the window's controls run their bodies again as a menu, sheet, popover, panel or picture viewer opens or closes over the window, though most show what they showed before",
                [
                    "MacButton": [.body: 22],
                    "MacCheckbox": [.body: 11],
                    "MacMenuOpener": [.body: 22],
                    "MacSortCriteria": [.body: 11],
                    "MacSortPill": [.body: 11],
                    "ModalHosted": [.body: 15],
                ]
            )
        ]
    )
}
