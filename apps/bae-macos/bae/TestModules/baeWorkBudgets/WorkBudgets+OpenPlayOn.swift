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
                "The pointer press dims the button before the picker opens.",
                ["IconHoverButtonStyle.Hovering": [.body: 2]]
            )
        ]
    )
}
