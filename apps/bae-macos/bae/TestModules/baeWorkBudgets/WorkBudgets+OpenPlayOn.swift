import BaeKitViews

extension WorkBudgets {
    static let openPlayOnTurns = TurnException(
        interaction: .openPlayOn,
        turns: 3,
        reason:
            "The session attaches the picker and updates the parent window as the panel takes the keyboard."
    )

    static let openPlayOnExceptions = exceptions(
        of: .openPlayOn,
        [
            (
                "The window updates the controls behind the menu or popover when its modal environment changes.",
                [
                    "MacButton": [.body: 4],
                    "MacCheckbox": [.body: 2],
                    "MacMenuOpener": [.body: 4],
                    "MacSortCriteria": [.body: 2],
                    "MacSortPill": [.body: 2],
                ]
            ),
            (
                "The session refreshes the picker content as its presentation updates the parent window.",
                [
                    "MacCastPopover": [.body: 3]
                ]
            ),
            (
                "The picker redraws its heading when the popover receives refreshed content.",
                [
                    "MacEyebrow": [.body: 2]
                ]
            ),
        ]
    )
}
