import BaeKitViews

extension WorkBudgets {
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
