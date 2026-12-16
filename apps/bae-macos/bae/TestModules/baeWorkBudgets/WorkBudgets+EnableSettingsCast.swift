import BaeKitViews

extension WorkBudgets {
    static let enableSettingsCastTurns = TurnException(
        interaction: .enableSettingsCast,
        turns: 3,
        reason:
            "The switch changes and the configuration read adds the receivers and conversion sections."
    )
}
