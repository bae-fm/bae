import BaeKitViews

extension WorkBudgets {
    static let showHistoryOfPersonTurns = TurnException(
        interaction: .history(.showHistoryOfPerson),
        turns: 3,
        reason:
            "Closing the filter menu and replacing the plays update the pane and its window"
    )
}
