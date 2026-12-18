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
                "The session refreshes the picker content as its presentation updates the parent window.",
                [
                    "MacCastPopover": [.body: 1]
                ]
            ),
            (
                "The pointer press dims the button before the picker opens.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            ),
            (
                "The picker redraws its heading when the popover receives refreshed content.",
                [
                    "MacEyebrow": [.body: 1]
                ]
            ),
        ]
    )
}
