import BaeKitViews

extension WorkBudgets {
    static let scrollDuringColumnChangeTurns = TurnException(
        interaction: .libraryGrid(.scrollDuringColumnChange),
        turns: 3,
        reason:
            "the window lays out once for each of the two widths and once for the scroll"
    )
}
